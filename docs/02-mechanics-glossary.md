# 02 — Mechanics Glossary v0.1

## FORCE / CHAKRA / AGILITY / POWER
Stats de familia `ATTRIBUTE`:
- FORCE -> Physical Attack y Physical Defense.
- CHAKRA -> Strategy Attack y Strategy Defense.
- AGILITY -> Speed.
- POWER -> HP.

POWER y HP no son sinónimos.

## Stats de combate principales
`PHYSICAL_ATTACK`, `STRATEGY_ATTACK`, `PHYSICAL_DEFENSE`, `STRATEGY_DEFENSE`, `SPEED`, `HP`.

## Attack %
`Attack +X%` afecta al ataque final según las reglas del juego y no debe convertirse automáticamente en FORCE/CHAKRA.

## Weaken Enemy Attack
`Weaken enemy's ATK +X%` es un stat defensivo del portador.

`Immune to X% enemy attack` se trata, con el conocimiento actual, como otra redacción de esa misma mecánica del portador.

No es lo mismo que `Decreases all enemies' Attack by X%`, que es una reducción aplicada al enemigo por una fuente pasiva.

## Bonus Damage After Attack
Puede ser alias de `FINAL_DAMAGE`. La equivalencia se registra explícitamente; nunca se deduce por similitud textual.

## Nature
`NONE`, `FIRE`, `WATER`, `EARTH`, `WIND`, `THUNDER`.

`NONE`/chakra inactivo es mecánico.

## Surpass limit
Expresiones como `can surpass limit` / `can exceed cap` se mapean a `CAN_EXCEED_CAP` cuando se confirme la equivalencia.

Caps conocidos actualmente:
- Crit: 90%.
- Block: 90%.
- S.Attack: 90%.

## Aura while alive
Una pasiva de formación no se limpia: existe mientras la fuente permanezca activa/viva.

## Character groups
“Naruto allies”, “Jinchuriki”, etc. son conjuntos explícitos de IDs.
