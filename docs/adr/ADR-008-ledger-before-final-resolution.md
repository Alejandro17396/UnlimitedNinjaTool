# ADR-008 — Contribution ledger antes de resolver stats finales

## Estado
Aceptado para v0.3.

## Contexto
Se conocen relaciones como `AGILITY -> SPEED`, pero no sus fórmulas cuantitativas ni el orden completo de multiplicadores. Sin embargo, sí conocemos muchas contribuciones directas de ninjas, Equipment y Accessories.

## Decisión
El primer evaluador produce un ledger trazable de contribuciones por stat/operación/fuente. La resolución del valor final del HUD será una capa separada (`StatResolver`).

## Consecuencia
El proyecto puede calcular correctamente todo lo confirmado sin inventar fórmulas internas. Los valores finales dependientes de fórmulas desconocidas se marcan como no resueltos.
