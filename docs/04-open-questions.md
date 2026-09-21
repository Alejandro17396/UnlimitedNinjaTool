# 04 — Open Questions v0.3

No convertir estas preguntas en suposiciones silenciosas.

## Relaciones entre stats
1. Fórmula cuantitativa FORCE -> Physical Attack / Physical Defense.
2. Fórmula cuantitativa CHAKRA -> Strategy Attack / Strategy Defense.
3. Fórmula cuantitativa AGILITY -> Speed.
4. Fórmula cuantitativa POWER -> HP.
5. Growth de cada atributo y momento exacto en que interviene.
6. Orden de aplicación de contribuciones directas a Combat Stats y multiplicadores como Attack%, HP%, Speed%, etc.
7. Confirmar si existen otras relaciones Attribute -> Combat Stat no documentadas.

## Caps
8. Interacción exacta entre bonus normales y bonus `CAN_EXCEED_CAP`.

## Stacking
9. Qué efectos suman puntos porcentuales.
10. Qué estados/debuffs multiplican el valor actual.
11. Orden de ENEMY_ATTACK_DOWN, WEAKEN_ENEMY_ATTACK y otras reducciones.

## Ranking
12. Definición exacta de “highest damage ally”.
13. Snapshot usado para highest/lowest.
14. Desempates.

## Timing
15. Orden exacto de Warrior Sakura.
16. Momento real de `ON_ATTACKED`.
17. Si un one-shot cancela todas las reacciones `ON_ATTACKED`.

## Status
18. Catálogo completo y semántica.
19. Cleanse vs dispel.
20. Pyroblast, Shatter Storm, Strong State, etc.

## Character groups
21. Miembros exactos de Naruto allies.
22. Miembros exactos de Jinchuriki.
23. Otros grupos.

## Progression
24. Stage de las capturas de Yin-Yang Equipment y Senju Accessories.
25. Valores reencarnados.
26. Convención para sets que llegan a R6.

## Fixtures
27. Combat type de Shodai.
28. Base attributes/growth de los tres ninjas.

## Static evaluator / final resolver
29. Fórmula exacta para convertir cada `ATTRIBUTE` en los `COMBAT_STAT` relacionados.
30. Orden real entre contribuciones flat, porcentajes sobre Combat Stats y stats globales como `Attack +X%`.
31. Momento/snapshot exacto para selectors `HIGHEST` / `LOWEST`.
32. Regla completa para resolver caps cuando se mezclan contribuciones normales y `CAN_EXCEED_CAP`.
