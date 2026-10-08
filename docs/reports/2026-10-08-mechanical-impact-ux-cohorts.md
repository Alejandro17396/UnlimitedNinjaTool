# Mechanical Impact — diseño y referencias por fecha

2026-10-08. Rama `feat/milestone-1-rust-core`; checkpoint B1/B2
`8f611c9f7923f6659be0d882d091be8e106ff361`. Entrega para revisión manual, **sin commit final**.

## Alcance aprobado

El usuario acepta la mejora funcional del motor y pide cerrar este milestone Ninja con:
disposición similar a Current Profiles, navegación clara entre tipos, leyenda/paleta y fecha de salida
con benchmark global o del periodo. Growth queda fuera del scorer. Control ofensivo y migración mecánica
de Equipment/Accessories quedan para otro chat; Current Profiles se conserva.

## Interfaz

- Kind y Evaluation siempre visibles. Gear utiliza Current Profiles con una explicación explícita.
  Ninja conserva su modelo y filtros al volver; elegir Current Profiles mientras estás en gear no pisa
  la selección guardada para Ninja. El antiguo control Kind interno se oculta únicamente en el wrapper,
  evitando controles duplicados; su componente/semántica independiente siguen disponibles.
- Se recupera el layout compacto: perfiles, refinamientos y lista a la izquierda; Why a la derecha.
  Ambos paneles tienen scroll independiente y8 resultados por página. En ventanas estrechas se apilan
  y comparten un contenedor con scroll, manteniendo accesibles todos los controles/contenido.
- Moderate azul, High turquesa, Very High violeta, Exceptional dorado; Minor gris. Leyenda ordinal
  visible1–5 y texto siempre presente. No se depende exclusivamente del color ni se alteran bandas.
- Cards muestran destinatario, Nature/requisitos, banda/capa primaria, magnitud nominal, capas fuertes
  secundarias y robustez cuando procede. Explicación completa, componentes y provenance permanecen lazy
  en Why. HP nunca es capa primaria de mitigación; no aparece una suma vectorial.

## Fecha y benchmark

Modelo `ninja-mechanical-discovery-v2`; nuevos DTO `ReleaseMonth`, `ReleasePeriod`, `BenchmarkMode`,
`MechanicalScope`. Los requests anteriores sin campos nuevos conservan defaults globales y los resultados.
Periodo inclusivo año/mes; UI Released since / Month y límite superior en el mes local actual.
All time quita el filtro y restaura Full catalogue. Fechas incompletas no se convierten en enero ni se
infieren del import; se excluyen de consultas fechadas con contador. Los81 Ninjas actuales tienen año/mes.

**Full catalogue**: restringe resultados por fecha y conserva la referencia MAX de81.
**Selected period**: reconstruye las22 poblaciones MAX con los emisores fechados en ese intervalo.
Base/Current se comparan contra esa referencia MAX; Role solo restringe resultados. Los aliados compatibles
siguen siendo del catálogo completo, distintos del emisor y sin incorporar su kit.

Se conserva exactamente la política de normalización previa, incluyendo templates, ceros/débitos, ratios,
percentiles, shrinkage, prevalencia y rare populations. No tuning. La banda puede cambiar al elegir otra
referencia; el valor nominal y los escenarios de rival permanecen iguales. No se evalúan growth/atributos base.
Las capas, las conjunciones y la envolvente General conservan el contrato anterior.

Ver [poblaciones completas por periodo](2026-10-08-mechanical-cohorts.md) y
[JSON con todas las filas/normalizaciones](2026-10-08-mechanical-cohorts.json).

| Referencia | Ninjas | Tanking Any M+/H+ | Damage Any M+/H+ | Anti-Control Any M+/H+ |
|---|---:|---:|---:|---:|
| Full catalogue | 81 | 46 /25 | 48 /25 | 52 /19 |
| 2023-12 a2026-10 | 34 | 22 /10 | 28 /11 | 27 /11 |
| 2025-01 a2026-10 | 21 | 12 /7 | 15 /9 | 13 /2 |
| 2026-01 a2026-10 | 9 | 5 /4 | 8 /5 | 7 /3 |

MAX/RoleAll/General/sin capa específica. Todas las combinaciones de recipient/minimum están en el informe.
Los mínimos observados que alcanzan Moderate/High no son nuevos thresholds absolutos.

## Caché y API

Los envelopes se comparten mediante Arc inmutable. La referencia global y cuatro matrices por intervalo
se cachean en el índice de identidad de catálogo. Regrading clona únicamente summaries; no muta el índice
global y reutiliza los contextos de etapas Base/Current. No hay combinatoria nueva de formaciones.
`discover_mechanical_impact` y `explain_mechanical_impact` incluyen scope/denominadores y referencia usada.
`get_mechanical_populations` admite request opcional; sin él devuelve las poblaciones globales anteriores.
Why mantiene transporte por registry de atoms, pérdidas cero de operaciones, débitos y provenance.

## Archivos y pruebas

Frontend: `DiscoveryEvaluation.tsx`, `MechanicalDiscovery.tsx`, `GuidedDiscovery.tsx` (solo ocultación
opcional de Kind), `mechanicalApi.ts`, `MechanicalDiscovery.test.tsx`, `style.css`.
Application: `mechanical_discovery.rs` y sus tests; Tauri `strategic.rs`.
Smoke: `tools/desktop-smoke.mjs`; informe reproducible: `tools/report-mechanical-cohorts.py`.
Docs46/CURRENT-STATE/START-HERE-NEXT-SESSION e informes actualizados.

Tests nuevos: cohortes reales34/21/9, matriz22 métricas, parámetros y ceros, filtro de fecha sin mutar
cards, métricas/envelopes/aliados conservados, Role independiente, fechas inválidas/mes desconocido,
cohorte vacía, roundtrip/defaults DTO, cambio gear/Ninja con filtros retenidos, reset All time, paginación13.
Se mantienen los once acceptance cases de la entrega anterior y tests legacy/gear/Phase A.
Validación final: Rust workspace **967 passed / 26 ignored / 0 failed**; frontend **574 passed**
en35 archivos. Tras los últimos ajustes,17 tests unitarios y4 de integración Rust y8 frontend
afectados pasan también. TypeScript, Clippy workspace/all-targets con warnings como errores,
rustfmt, Prettier y git diff-check pasan. Build Tauri DEBUG empaquetada completada.
Los tres smokes reales WebView pasan: Guided Discovery, evidencia B1/B2 y Mechanical discovery.
Incluyen los once acceptance cases, comparación legacy, scroll en1280×640, paginación,
periodo/reference por IPC, Why y regreso desde gear con filtros conservados.

### Mediciones DEBUG

Run final `target/desktop-smoke-hoLS9C` (mediciones locales, no SLA):

- Primera consulta IPC:3911ms; construcción inicial del índice:3761ms.
- Referencia2025-01 a2026-10 (21 emisores): reconstrucción de22 poblaciones **1.40ms**;
  consulta11.47ms, repetición con caché10.19ms; IPC79.27ms,7 resultados.
- Why de los once casos: IPC44–153ms; proyección14–69ms; resolución Allies9.5–58.4ms.
  Payload74–203KB. El coste inicial global y los payloads de búsqueda amplios siguen siendo
  límites de esta build; se evita reconstruir proyecciones por cada corte.
- Shodai:480 contextos candidatos de receptor/Nature examinados,24 proyecciones y4 grupos
  de explicación equivalentes. No son480 aliados distintos ni una búsqueda de equipos.

Capturas finales de revisión:

- [Mechanical Impact y disposición compacta](../../target/desktop-smoke-hoLS9C/mechanical-impact-comparison.png).
- [Selected period y Why con referencia explícita](../../target/desktop-smoke-hoLS9C/mechanical-period-benchmark.png).
- [Current Profiles para comparar](../../target/desktop-smoke-hoLS9C/current-profiles-comparison.png).
- [Segunda página tras scroll](../../target/desktop-smoke-hoLS9C/mechanical-scroll-page-two.png).

Logs locales: `target/mechanical-ux-workspace.log`, `target/mechanical-ux-frontend.log`,
`target/mechanical-ux-clippy.log`, `target/mechanical-ux-build.log`,
`target/mechanical-ux-smokes-final.log`. Capturas/logs permanecen en target ignorado;
este informe y las poblaciones quedan en documentación versionable.

## Prueba manual

Usar:
`C:\Users\Alex\Documents\Codex\UnlimitedNinjaTool\src-tauri\target\mechanical-review\debug\unlimited-ninja-desktop.exe`.
Cierra la instancia anterior y vuelve a abrir ese DEBUG; frontend empaquetado, sin servidor Vite.
Binario de revisión actualizado el2026-10-08 a00:28:24 (Europe/Madrid),49,388,032 bytes.

1. Guided Discovery / Ninjas / Mechanical Impact: comprobar disposición, scroll de lista y Why,
   paginación y leyenda. Tanking+Anti-Control/Any/High/Max/All time sigue mostrando9 resultados.
2. Cambiar Equipment → Accessories → Ninjas desde la cabecera. Gear conserva Current Profiles;
   Ninja recupera modelo/filtros. Comparar el layout con Current Profiles sin perder la navegación.
3. Solo Tanking/Any/High/Max, Released since2025/Month01. Full catalogue mantiene las bandas globales.
   Elegir Selected period: referencia21 Ninjas,7 resultados en el catálogo actual y límite2026-10.
   Abrir Why y comprobar reference21, estadísticas/normalizaciones y valores nominales.
4. Cambiar2026/01: referencia9 Ninjas, TankingHighAny4. RoleSupporter no cambia reference9 ni aliados.
   Volver All time: referencia81 y benchmark Full catalogue. Probar Damage y Anti-Control igualmente.
5. Base/Current mantienen referencia MAX. Current usa Awakening guardado, nunca Nature inferida.

## Límites y cierre

Las bandas son relativas a una referencia declarada. Una cohorte pequeña puede dejar algunas métricas
sin banda; no implica ausencia de contribución ni se compensa ajustando thresholds. Orden entre capas
incomparables sigue siendo estable, sin ranking absoluto. No hay Control mecánico, gear mecánico,
growth scoring, eHP, frecuencia/meta weighting, rival específico, Library badges ni equipos completos.
Tras la revisión manual se podrá cerrar este milestone; el siguiente handoff tratará Control/gear en otra
conversación. No se ha creado ese chat ni se ha iniciado su implementación.
