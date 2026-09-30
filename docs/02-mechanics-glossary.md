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

Ningún ninja tiene Nature intrínseca: es una elección de la build (`ProfileNinja`, ADR-002). Sólo cambia un resultado a través de efectos cuyo selector usa `natures`; el Ninja Builder (M6) informa cuántos efectos resueltos del ninja lo hacen y no finge efecto cuando son cero.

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

## Pack 0.6.0 terminology (ADR-025)

- **Punch Rate** (`stat:punch_rate`, `RATE_STAT`, no known cap). Related to the mechanic that can grant an extra round/turn to another compatible ally in the formation when the ninja acts (for example a Support granting an extra round to another Support according to their positions). It can receive buffs and debuffs, for example `Decreases enemies' punch rate by 45%` is Punch Rate −45 percentage points on the enemies, and it can be far above 100%. The exact position rule that decides which ally receives the extra round is **not known** and no extra-round logic exists; the evaluator only records the modification.
- **Attack Reduction Resistance** (`stat:attack_reduction_resistance`, `RATE_STAT`, no known cap; wording `Immune to X% attack reduction`). Resistance against effects that reduce the bearer's own Attack (for example the Weaken Enemy Attack of an opponent or the Attack reduction of Wind Release/Wind Escape). It is not total immunity, not Attack +X%, not Weaken Enemy Attack, not Damage Reduction and not Final Damage Reduction.
- **Weaken Enemy Attack vs Attack Reduction Resistance.** `stat:weaken_enemy_attack` is a defensive stat of the bearer (wording `Weaken enemy's ATK +X%`, also `Immune to X% enemy attack`, ADR-005). Attack Reduction Resistance is a different stat and Shodai's `Immune to 10% enemy attack` stays on Weaken Enemy Attack. `Decreases enemies' attack by X%` is an ordinary `stat:attack` modification of the enemies.
- **Reflect Resistance** (`stat:reflect_resistance`, `RATE_STAT`, no known cap; wordings `Immune to X% reflect rate` and `Immune to X% damage reflection`). Resistance against reflected damage; it is not the bearer's own Reflect Rate and not an absolute immunity. Historical normalization: Natsu (`mechanic:damage_reflection`) and Nezuko (`mechanic:reflect_rate`) recorded 150% as immunity mechanics with two different IDs and were migrated to this stat in 0.6.0. No reflect formula exists.
- **Control Resistance.** `Immune to X% control rate` means `stat:control_resistance` +X (alias added). Shodai's 55%, previously `ADD_IMMUNITY mechanic:control_rate`, was migrated in 0.6.0.
- **Absolute immunities** (super dodge, s-super dodge, death seed, poisonous wind, weakened state, …) stay `ADD_IMMUNITY mechanic:*` without a value; they are never turned into percentage resistances.
- **Incinerate / Burn** is a periodic damage (DoT) status. `Incinerates enemies with 70% rate for 2 rounds` is guaranteed application (no chance), 2 rounds, coefficient 70% of the applier's Attack (`PRIMARY_ATTACK`). The damage is due on the affected ninja's turn, before its action. The registry stores identity, duration, basis, coefficient (`magnitude`) and timing only. Defense, shields and DoT-specific protections intervene, but the mitigation formula is **not defined**: it is pending ScenarioEvaluator, `bypasses: []` is not a mitigation model, and nothing computes periodic damage.
- **Penetration damage** is the canonical `PIERCE` damage type. **Wind Escape** is an alias of Wind Release (`status:wind_release`).
