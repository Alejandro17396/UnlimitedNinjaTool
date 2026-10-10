# Descubrimiento guiado de sets completos

Implementación del 10 de octubre de 2026. La navegación principal ofrece Ninjas,
Equipment y Accessories con una misma leyenda y distribución. Se retira el selector
Mechanical Impact / Current Profiles. El evaluador de ninjas conserva sus cálculos,
destinatarios, etapas, capas, mínimos y cumplimiento. Las selecciones se conservan
por categoría y al salir de la vista.

Los equipos se evalúan con seis piezas y los accesorios con las ocho, siempre en su
refinamiento máximo registrado. Los bonos acumulativos de equipos se extraen una
sola vez desde la unidad completa; accesorios incluye las cuatro parejas y el bono
completo. No hay selector de combinaciones o etapas parciales.

Los perfiles numéricos son Tanqueo, Daño, Anticontrol y Potenciación CC. Las
contribuciones corresponden al portador y se proyectan en un contexto compatible.
Tanqueo y Daño conservan las capas DR/AIR, Final Damage y ATK/DEF; este último
continúa como vector. HP y los contadores se explican por separado. Anticontrol
utiliza CC Resistance propio; Potenciación CC utiliza Control Rate propio. Estados
activados por habilidad/golpe no se suman como bonificaciones numéricas permanentes.

Aplicación de estados sustituye a Aplicación CC para sets. El destino se activa
únicamente con ese perfil: Cualquiera selecciona el mejor lado; Tu lado incluye
portador y aliados; Enemigos exige estados sobre enemigos; Ambos lados crea dos
requisitos independientes. La petición omite el destino si no se buscan estados.

Cada identidad limpiable pesa 1 y cada identidad no limpiable pesa 3. Una
probabilidad de activación declarada y válida ajusta el peso. Las tasas de aplicación
CC se preservan, incluso superiores a 100, sin interpretarlas como probabilidades
finales. Estos casos se señalan como provisionales. Repeticiones, número de blancos
y resultados alternativos no incrementan indebidamente la cantidad de estados.
No se puntúa la identidad/magnitud del estado ni la inmunidad de un rival hipotético.
Limpieza desconocida o destino sin resolver quedan pendientes, con fuente conservada.

La lectura admite acciones estructuradas, mecánicas documentadas y la aplicación
original de un estado con identidad registrada cuando la fuente no contiene JSON
documentado. Un JSON documentado inválido no impide consultar el resto del catálogo.
La explicación muestra fuentes, activación, duración, limpieza, condiciones y la
ayuda existente para el efecto del estado.

Las poblaciones MAX se reconstruyen desde el catálogo activo por categoría y
componente, mediante el normalizador existente de mediana/percentil. No se fuerza
Exceptional. El índice se reutiliza con la misma identidad del catálogo; una revisión
nueva o archivo de contenido reconstruye referencias. Las tarjetas se ordenan por
requisitos cumplidos y después por número de Exceptional, Very High, High, etc.,
sin sumar perfiles heterogéneos. Cada tarjeta y su explicación muestran las bandas
de los criterios seleccionados.

El paquete de referencia tiene 55 equipos y 49 accesorios. En el cierre inicial,
antes de incluir Weaken Enemy Attack, tanqueo de equipos no producía Exceptional.
El anticontrol de accesorios sí.
Uchiha conserva tres DoT con destinatario conocido; Poison está pendiente porque
el registro original indica destino UNKNOWN. Branded aplica dos estados a cada
lado, con cuatro aplicaciones distintas en total; Cualquiera valora un solo lado.

Validación: suite completa frontend (634 pruebas en el primer cierre; después una
prueba adicional de categoría inactiva), 37 pruebas focalizadas finales, 6 pruebas
de integración Rust sobre el paquete real, 2 pruebas de ponderación/alternativas,
31 pruebas del proyector y 8 pruebas de descubrimiento de ninjas. TypeScript/Vite,
Rust y Clippy/Tauri sin errores. La prueba nativa de WebView2 usa perfiles debug
aislados y verifica filtros mixtos, ambas categorías, destinos, explicaciones,
conservación de selecciones, EN/ES y ventanas de 1280×850 y 960×640. Comprueba los
bytes de ambas bases antes/después. Las comprobaciones públicas antiguas del
selector Current Profiles se sustituyen por la navegación unificada; sus APIs
conservan las pruebas de compatibilidad.

El ejecutable habitual `target/release/unlimited-ninja-desktop.exe` se recompila
correctamente. No se instala otro paquete de datos ni se crea un commit. Los cambios
EN/ES anteriores del workspace se conservan.

SHA-256 del cierre inicial del ejecutable habitual:
`94324fd58dbb47cba72503add97afaf10d147dfce3dd51c7baac22adc983089c`.
La prueba nativa de sets y la de ninjas pasan en
`target/desktop-smoke-nPukqt`; la repetición final del ajuste para ventana compacta
pasa en `target/desktop-smoke-eoEWwO`, con ayuda contextual y salida/retorno a la guía.
Estas pruebas usan debug: la redirección del perfil de prueba no existe en release.

## Corrección de Weaken Enemy Attack y auditoría de totales

La suma de bonos completos ya se hacía por igual para ataque y defensa. Pain
equipo suma 40 + 50 + 60 = 150% para cada canal de defensa; Truth-Seeking R2
suma 15 + 20 + 15 = 50% de Attack. No se suma defensa física con estratégica.
Las medianas se calculan sobre esos totales por set, no sobre los bonos parciales.

El fallo era omitir `AttackDefenseComponent::WeakenEnemyAttack` al transformar el
vector en métricas de descubrimiento. Se añade `WEAKEN_ENEMY_ATTACK` únicamente a
las métricas evaluadas por equipos/accesorios. Se conserva como stat defensivo del
portador (ADR-005), con su propia población, sin convertirla en un debuff global ni
sumarla con DEF o con Enemy Attack Down. Cualquiera de los dos mecanismos aporta
al canal defensivo de supresión; la banda del canal utiliza el mejor de ellos.
No cuentan como dos mecanismos independientes para una promoción por combinación.
El conjunto de métricas y las poblaciones de descubrimiento de ninjas no cambian.

Pain equipo aporta Weaken Enemy Attack 30%, Moderate entre 40 equipos cuya mediana
es 30%. Su defensa 150%, mediana 30% entre 11 contribuyentes, obtiene Very High:
ratio 5, percentil bruto 95,45%, percentil ajustado 85,71%. Exceptional exige 93%
ajustado. Al dejar de considerar ausente la supresión se elimina la penalización
de una banda y Pain pasa de High a Very High. Pain accesorios aporta 25%, Moderate
entre 38 contribuyentes, mediana 25%; su tanqueo global continúa High.

Truth-Seeking sigue Exceptional en daño por Attack 50%, mediana 30% entre 30
equipos: ratio 1,6667 y percentil ajustado 93,94%. Weaken Enemy Attack no se incluye
en daño. Ignore Defense 25% continúa como evidencia del vector; no se incorpora
todavía a una banda ofensiva. Requiere una política distinta de Enemy DEF Down,
no la conversión automática de una en otra.

La explicación gráfica muestra los totales completos, la diferencia de alcance
entre ambos tipos de supresión, y para cada componente su mediana, tamaño de
población, percentil ajustado y relación con la mediana. La corrección permite
Exceptional en un equipo cuando sus bandas justifican la combinación; no se
otorga por ser el máximo nominal.

Validación de la corrección: 7 pruebas de integración de sets (incluyendo los
totales originales de Pain y Truth-Seeking), 8 pruebas de descubrimiento de ninjas,
27 pruebas unitarias de application, 37 pruebas frontend focalizadas y Clippy sin
advertencias. La prueba nativa
comprueba los mismos totales y bandas mediante IPC, además de mostrar la nueva
evidencia en la interfaz.
La prueba nativa pasa en `target/desktop-smoke-006UGS`; ambas bases de datos
permanecen byte a byte iguales. Capturas de equipos, estados de accesorios,
español y ventana compacta conservadas en ese directorio.

Ejecutable habitual recompilado con la corrección:
`1610f51b181ad8e19782b80948d5b5650177c476db7a9b29bba112e2059e934a`.

## Ajuste de magnitud y desempate de tanqueo ATK/DEF

Se elimina la excepción que permitía a un outlier saltarse el guard de magnitud
en los componentes defensivos ATK/DEF de equipos y accesorios: DEF física,
DEF estratégica, Enemy Attack Down y Weaken Enemy Attack. Su banda es el mínimo
entre la banda por percentil ajustado y la banda por relación con la mediana.
La detección de outlier se conserva como evidencia. El normalizador por defecto
de ninjas, Damage, DR/AIR, Final Damage, anticontrol, Control Rate y estados no cambia.

Sand Burial R1 aporta 32 de Weaken Enemy Attack frente a mediana 25 entre 38
accesorios. Su percentil ajustado 95,12% era Exceptional, pero su ratio 1,28 es
Very High. Ese último requisito ahora se respeta: su supresión y su capa ATK/DEF
quedan Very High, igual que Flamvell y Yaksa.

Para búsquedas de un único perfil Tanking con capa ATK/DEF explícita se añade
un desempate continuo, después de comparar cumplimiento y bandas. Se calcula:

`índice = sqrt(ratio_DEF * ratio_supresión)`

Cada ratio es la contribución nominal completa del contexto compatible dividida
por la mediana de su propia población MAX. DEF usa el mayor ratio de los dos
canales físicos/estratégicos; supresión usa el mayor ratio entre Enemy Attack Down
y Weaken Enemy Attack. No se suman canales, estadísticas heterogéneas, AIR, FDR,
HP ni resistencias. Una contribución ausente tiene ratio cero. Es una media
geométrica con pesos iguales, una decisión de clasificación, no una fórmula de
daño recibido ni un aumento de banda. El desempate también elige el contexto
compatible, por lo que tarjeta y explicación conservan exactamente el mismo índice.
Fuera de esta consulta no se añade índice ni cambia el criterio de desempate.

Catálogo de referencia: Flamvell `sqrt((100/37,5)*(25/25)) = 1,632993`,
Yaksa `sqrt((99/37,5)*(25/25)) = 1,624808`, Sand Burial
`sqrt((50/37,5)*(32/25)) = 1,306395`. Entre ellos el orden es Flamvell, Yaksa,
Sand Burial; los tres cumplen Very High. La explicación gráfica muestra ambos
ratios, el índice y su alcance.

Validación: 8 pruebas de integración de sets y 8 de descubrimiento de ninjas,
37 pruebas frontend focalizadas y Clippy sin advertencias. La prueba nueva usa
los totales del catálogo, comprueba bandas, orden, índices y equivalencia entre
tarjeta/explicación, además de excluir el desempate de consultas mixtas y otras
capas. Arcane conserva Exceptional en DR/AIR y Truth-Seeking conserva Exceptional
en daño.

Ejecutable habitual recompilado con el ajuste de magnitud/desempate:
`0fe6f9dedcaeadc4dd7dabc9158d5a1d918d822c6fddafc904a5cdf211c85d42`.

La prueba nativa pasa en `target/desktop-smoke-Ya1xcC`: valida el orden por IPC,
Flamvell primero en la vista ATK/DEF, fórmula visible `sqrt(2,67*1)=1,63`,
retención de filtros, estados, EN/ES y ventana compacta. Ambas bases de datos
permanecen byte a byte iguales. Captura dedicada:
`complete-sets-atkdef-tie-break.png`.

## Cierre aceptado

El usuario acepta la implementación y autoriza cerrar el commit el 2026-10-10.
Se incluye únicamente descubrimiento guiado; el trabajo anterior de EN/ES queda
pendiente. La versión aislada del commit, construida desde HEAD más este cambio,
compila con TypeScript y pasa 36 pruebas frontend focalizadas. La prueba adicional
de cambio de idioma permanece junto al trabajo de EN/ES. El script de prueba
nativa incluido conserva la validación de sets, filtros, bandas y desempate, sin
depender del selector global de idiomas pendiente.
