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
Es un alias confirmado de `FINAL_DAMAGE`. La equivalencia se registra explícitamente; nunca se deduce por similitud textual.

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

## Confirmed terminology (Milestone 5A)

- Bonus damage after attack = Final Damage (definitive).
- Weaken Enemy DEF = Ignore Defense, an offensive wearer stat; it does not reduce Defense. Armor Break reduces Physical/Strategy Defense separately.
- Immune Weak DEF / Immune Weaken DEF = Resistance to Ignore Defense.
- Crit DMG = Crit Damage; Iron Will Crit = Crit Rate.
- Confirmed defensive Decrease enemy CC Rate / Decrease success rate of enemy control skills = wearer Control Resistance. Legacy cc_resistance maps to control_resistance. Do not apply fuzzy normalization to future ambiguous prose.
- Wind Release(X) = wearer Weaken Enemy Attack +X while the status lasts, not Damage Taken reduction. Wind Escape is an alias; bare Shield remains contextual.
- Amenotejikara / Shielding State / Position Interchange share identity. Protection is direct enemy skill damage, excluding S.Crit, S.Block, Pierce, DoTs and Poisonous Wind. The generic source description does not broaden it.
- Shatter Storm / Breaking Wind share identity; default Attack and both Defenses +15%.
- Incinerate / Burn share one uncleansable DoT identity.
- Upwind / Headwind default Healing Rate and CC Resistance -30%; earlier 40% information was corrected by the user. Explicit applications override defaults.
- Immune Control State / CC-free State is cleansable immunity to all CC, not +100% resistance.

Profiles are in data/reference/stats.json. Their presence does not imply scenario execution. Unknown legacy Forbid Fury mechanics/removal remain absent.
