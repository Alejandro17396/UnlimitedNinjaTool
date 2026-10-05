# 00 — Product Scope

## Objetivo
Aplicación de escritorio para Unlimited Ninja que permita explorar contenido, construir combinaciones manualmente, calcular estadísticas y guardar configuraciones. Los optimizadores reutilizarán el mismo evaluador que el modo manual.

## Fases
### Fase 0 — Modelo
Ninjas, stats, naturalezas, Equipment, Accessories, efectos, estados, awakenings, perfiles y formaciones.

### Fase 1 — Catálogo
Buscar, filtrar y consultar ninjas, Equipment y Accessories.

### Fase 2 — Constructores manuales
- Equipment Builder: 6 piezas y bonus 2/4/6.
- Accessory Builder: 8 piezas, parejas y posible bonus de 8.
- Guardar combinaciones con nombre elegido por el usuario.

### Fase 3 — Ninja Builder
Seleccionar ninja, configuración persistente del perfil, Equipment y Accessories; calcular y desglosar el resultado.

### Fase 4 — Formation Builder
Main Character + 4 Special Ninjas. Aplicar pasivas cruzadas, naturalezas, roles, grupos y targets especiales.

_Estado (M11, ADR-036): primera versión implementada como workspace manual de hasta cuatro miembros editables (el Main es informativo y no participa en la evaluación) con evaluación estática conjunta, procedencia fuente/receptor y Saved Formations. Grupos por franquicia, posiciones mecánicas, enemigos y escenarios siguen fuera._

### Fase 5 — Optimización independiente
Equipment Optimizer y Accessory Optimizer.

### Fase 6+ — Optimización compuesta
Ninja Build, Formation y Full Formation Optimizer.

## Fuera de alcance inicial
- simulador completo por rondas;
- backend obligatorio;
- cuentas online;
- sincronización cloud;
- app móvil;
- parser que “adivine” semántica de textos.

## Principio
Los objetos concretos del juego son datos. El código implementa reglas generales; evitar lógica específica por ninja/set.
