# ADR-009 — StaticEvaluator no ejecuta eventos de combate

## Estado
Aceptado para v0.3.

## Contexto
El contenido mezcla pasivas permanentes con `ON_SKILL`, `ON_ATTACKED`, pérdida de HP y otros eventos.

## Decisión
`StaticEvaluator` aplica automáticamente efectos `ALWAYS` y auras permanentes. Los triggers de evento se conservan estructurados pero se delegan al futuro `ScenarioEvaluator`.

Selectors no deterministas (`RANDOM`) o rankings sin semántica confirmada se devuelven como no resueltos en lugar de inventar un target.

## Consecuencia
La primera calculadora se mantiene determinista y útil, pero el schema sigue preparado para escenarios posteriores.
