# 47 — Control en Guided Discovery (Hito B)

Estado histórico: primer recorrido especializado, sustituido por los cinco perfiles de Mechanical Impact. Hito B aprobado y cerrado el 2026-10-10; ver [contrato vigente](48-mechanical-cc-components.md) y [cierre](reports/2026-10-10-control-hito-b-cierre.md). Las capacidades y explicaciones descritas aquí se reutilizan; este documento no autoriza un segundo recorrido principal. Base: Hito A
`5442c532700a3c3d359fc352236b6be895eec205`.

## Integración

La pantalla sigue siendo GuidedDiscovery: sesión, etapa Base/Current/Max, filtro de rol, tarjetas,
paginación, carga, protección frente a respuestas obsoletas, Por qué y navegación a Biblioteca.
DiscoveryEvaluation añade un acceso directo a Control. No hay persistencia nueva ni simulador.

`engine::strategic::control` proyecta los EntitySignals ya extraídos y resueltos por etapa. Estado,
tasa, objetivo, duración, variante, fuente y grupos vienen del Hito A; no se reinterpreta texto.
`application::strategic_discovery` comparte índice/cache y reglas Current. Card/Explanation añaden
ControlReport. El paquete, dominio declarativo e importador del Hito A permanecen intactos.

`DiscoveryRequest.control` activa la consulta declarativa junto con CONTROL. Sin ese campo se
conserva la consulta v1 exacta. La UI lo envía solo para Ninjas: Equipment y Accessories conservan
Control v1 y sus resultados. Tanking/Damage/Anti-Control siguen usando match_profile sin cambios.
Una consulta mixta exige sus bandas habituales y capacidad de Control separadamente. No se
introducen bandas ficticias ni se modifican poblaciones, carrier o híbridos del motor anterior.

## Dealer, apoyo y compatibilidad

- Dealer: al menos una aplicación estructurada de CC enemigo; Control Rate por sí solo no basta.
- Support: Control Rate favorable o reducción favorable de resistencia enemiga; incluye aumento
  propio, que el selector distingue de apoyo a otros. Puede cumplir ambas funciones.
- RATE_BASED conserva tasa base en puntos. DIRECT no es base 100 ni recibe mejoras ficticias de
  Control Rate/resistencia. No se calcula probabilidad final ni se suman tasas de estados.
- La pareja elegida representa uso conjunto potencial, no una formación guardada. Reutiliza
  ninja_actor/target_candidates para género, rol, naturaleza, grupos, propio/exclusión del emisor.
- Sin naturaleza fija, un aura por naturaleza es potencial. Random/ranking, eventos y condiciones
  no se garantizan. Las reducciones enemigas restringidas conservan objetivo y alcance: una
  reducción al enemigo con mayor resistencia no se convierte en global.
- APPLICABLE significa compatibilidad/elegibilidad en el contexto, no un buff externo ya activo,
  ni éxito garantizado. El apoyo queda nominal y conserva fuente, condiciones y etapa.

## Componentes, filtros y orden

Por defecto se ordena por nombre. Otras opciones comparan **un componente**, descendente, y luego
nombre/id: intentos globales no limpiables, intentos globales, indicador de apertura Supporter.
No se fusionan tasa, alcance, duración, limpieza, Agility y Speed en un número arbitrario.
La función del estado explica impedir actuar, forzar Normal Skill o provocar autoataque. Su
relevancia y counters se muestran contextualizados, sin tiers universales ni excepciones por ninja.

Los contadores son intentos seleccionados por habilidad/activación, no éxitos ni número de enemigos.
Cada grupo OR aporta una selección; grupos distintos son independientes. Una propiedad cuenta como
común al OR solo si todas sus ramas la cumplen. Las habilidades distintas nunca se suman como
simultáneas. Los procs/condiciones se separan: Hotaru tiene uno sin proc y hasta dos posibles con
un único 35% por uso para el segundo. Las comprobaciones AND siguen independientes por estado/objetivo.

Filtros: Dealer/Support/Both, nombre, función del estado, RATE_BASED/DIRECT, no limpiable y global.
Los filtros de estado deben coincidir en la misma aplicación; una rama OR posible sigue visible.
Min Band/Tier/Lens gobiernan únicamente los otros perfiles seleccionados en una consulta mixta.
La capacidad nominal de una skill no desaparece al usar Guaranteed en el perfil antiguo.

## Apertura y prevención

Rol, Agility de ficha/growth y modificadores de Speed/Agility se presentan por separado.
Supporter es indicador favorable por escalado de rol confirmado, sin fórmula ni valor inventado;
Assaulter y Vanguard no se excluyen. Solo talentos/auras resueltos, estáticos, inmediatos y compatibles
son elegibles antes de la habilidad. Buffs de skill, temporales, condicionales, probabilísticos o
que no alcanzan al aplicador no mejoran iniciativa inicial. La pareja muestra además aportes del
candidato que pueden alcanzar al dealer, sin atribuirlos como ya activos. DIRECT no impide Speed.

Counters: inmunidades, protecciones de CC, resistencia específica a Seal y limpieza potencial
documentados en EntitySignals. Reutiliza classify::status_of (mechanic → status). Conserva entidad,
etapa, selector y evento; puede incluir Ninja/Equipment/Accessories del catálogo evaluado. Una
limpieza genérica no certifica compatibilidad y solo se presenta frente a CC limpiable.
No limpiable no significa irresistible; resistencia no es inmunidad. Ausencia de counter
registrado no demuestra que no exista. No se presupone ningún enemigo o accesorio equipado.

## Contrato y límites

ControlQuery: función, orden, búsqueda, dealer potencial, naturaleza, función del estado, mecanismo,
persistencia/globalidad. Campos default/opcionales mantienen compatibilidad.
ControlReport: aplicaciones completas y nombres de habilidad; grupos por habilidad; aportes de apoyo
con compatibilidad; apertura propia y hacia pareja; rol/Agility; protecciones y counters con fuente.
Fuentes avanzadas/diagnóstico conservan identificadores técnicos. Presentación nueva EN/ES sigue locale
sin reescribir recursos EN/ES anteriores pendientes. Estado desconocido y variantes
PUBLISHED_UNSPECIFIED se conservan; no se inventan variantes, desempates ni valores.

Fuera de alcance: velocidad final/escalados numéricos de rol, fórmula de probabilidad de CC,
turnos/Fury, ejecución de skills, builds enemigos y simulación de equipamiento. Current resuelve
despertar de Saved Ninja Builds, nunca una naturaleza guardada ni una formación implícita.

## Revisión aislada

Abrir **Revisar-Control-Hito-B.cmd**, que reutiliza el lanzador seguro con -Milestone B. Cada ejecución
crea un perfil nuevo en target/control-manual-review e instala el paquete completo. SQLite y WebView2
son independientes del perfil personal. open-review.cmd reabre sin sobrescribir; exige mismo hash
del ejecutable. No abrir el EXE directamente si se desea aislamiento. -PrepareOnly genera informes.

DEBUG: src-tauri/target/control-review/debug/unlimited-ninja-desktop.exe.
cc_review valida paquete/SQLite y conserva diagnóstico A. control_review consulta DiscoveryIndex
BASE/MAX sobre el paquete y genera diagnostic/control/control-diagnostic.md y JSON. Rechaza un
directorio existente o fuera de target. tools/control-review-smoke.mjs compara IPC real con Rust,
verifica ocho ejemplos en UI, DIRECT/EN/ES y hash SQLite; solo termina su proceso hijo.

1. Guided Discovery → Control; Base/Max; buscar un ninja y abrir Por qué. Los controles principales
   permanecen compactos; abrir «Combinación y filtros de estado» para pareja, naturaleza y propiedades.
2. Shikamaru/Anko: dos intentos globales independientes; aumento propio cuando está documentado.
3. Baryon: dos intentos seleccionados y una pareja OR; Kurotsuchi: dos parejas independientes.
4. Hotaru: un intento DIRECT sin proc y otro posible por único 35% por uso.
5. Elegir Hotaru como pareja y Nezuko como candidato: Control Rate no mejora DIRECT.
6. Elegir Shikamaru como pareja, comparar Water/Fire para aura de Nezuko; sin naturaleza es potencial.
7. Daiguren Toshiro: Charm global 95, Assaulter admitido; capacidad y apertura diferenciadas.
8. Filtros, orden, EN/ES, Biblioteca y perfiles/gear anteriores; ningún dato personal debe cambiar.

Resultados de implementación, pruebas y alcance del working tree:
[informe del Hito B](reports/2026-10-09-control-hito-b-implementacion.md).
