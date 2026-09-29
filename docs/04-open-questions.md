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
24. Stage de Senju pendiente. Yin-Yang confirmado por el usuario: BASE (78500/785000) y R2 (86500/865000); R1 sin datos.
25. Valores reencarnados.
26. Convención para sets que llegan a R6.

## Fixtures
27. Combat type de Shodai.
28. Base attributes/growth de Nezuko y Shodai pendientes; los de Natsu ya están registrados.

## Static evaluator / final resolver
29. Fórmula exacta para convertir cada `ATTRIBUTE` en los `COMBAT_STAT` relacionados.
30. Orden real entre contribuciones flat, porcentajes sobre Combat Stats y stats globales como `Attack +X%`.
31. Momento/snapshot exacto para selectors `HIGHEST` / `LOWEST`.
32. Regla completa para resolver caps cuando se mezclan contribuciones normales y `CAN_EXCEED_CAP`.

## Milestone 5A resolutions and remaining questions

Confirmed catalogue registry semantics supersede the older broad status questions above for supplied definitions. Strong State(20%) affects both stats; Radiance ranks absolute current HP and deals NORMAL Strategy damage. Guren group chance is once per activation; Water includes eligible self; reactions wait for the entire attack and require survival. AFTER_SKILL means after complete skill resolution.

Still open: equal-value ranking ties, other unconfirmed timing and chance semantics of future content. None block catalogue storage. Forbid Fury has no supplied full profile. Upwind ALL ENEMIES is accepted from wording without independent empirical verification. Senju stage, Yin-Yang R1 and Iron Will R1 remain unrecorded.

## Before Ninja Builder (M5B follow-up)

Supply real Ninja/formation context before resolving nature/role/character-dependent Equipment effects or weapon compatibility. Define final-stat formulas and cross-source cap/stacking resolution before converting contributions into HUD values. Future progression labels outside BASE/Rn require an explicit ordering policy. Scenario ranking ties, timing and future chance wording remain open; none blocks temporary Equipment contribution evaluation. No saved-build contract is introduced by M5B.

## Before the Accessory Builder (M5C, not started)

Undefined and not to be invented: how a pair bonus and the 8-piece bonus resolve their stage when pieces have different stages or come from different sets; the ordering of accessory stage labels beyond `BASE`/`Rn` (Senju is `UNSPECIFIED`, never `BASE`); which context (actor/formation) an accessory effect needs. Advanced semantic library filters are deferred until both builders exist.

## Izanami accessories (ADR-022)

Whether dead, removed or inactive allies are eligible for the `PER_TARGET` Bond/Strong rolls is unconfirmed and left to ScenarioEvaluator; it does not block the catalogue or the Accessory Builder. R2 for this set is not recorded.
