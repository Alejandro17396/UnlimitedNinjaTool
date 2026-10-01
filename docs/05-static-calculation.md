# 05 — Static Calculation v0.1

## Objetivo
Definir el comportamiento del primer evaluador útil de la aplicación sin fingir que conocemos las fórmulas internas completas del juego.

El `StaticEvaluator` no intenta reconstruir el valor final del HUD cuando una fórmula es desconocida. Su responsabilidad inicial es:

1. determinar qué efectos permanentes están activos;
2. determinar a qué actores afectan;
3. acumular contribuciones compatibles;
4. conservar separadas las operaciones que pertenecen a etapas matemáticas distintas;
5. producir un ledger trazable por fuente;
6. señalar qué partes no pueden resolverse todavía.

## Principio: contribution ledger antes que final stat resolver

Ejemplo válido aun sin conocer `AGILITY -> SPEED`:

```text
AGILITY
  +96,000  Senju Bangle + Bracelet

SPEED
  +86,500 flat  Equipment Boots
  +118 pp         Natsu talent
```

El evaluador NO debe inventar:

```text
Final Speed = ...
```

hasta disponer de la fórmula correspondiente.

## Familias de stats

La taxonomía `ATTRIBUTE`, `COMBAT_STAT`, `RATE_STAT`, etc. sirve para clasificar datos, no para afirmar un orden matemático completo.

Relaciones como:

```text
AGILITY CONTRIBUTES_TO SPEED
POWER   CONTRIBUTES_TO HP
```

son relaciones conocidas con fórmula actualmente `UNKNOWN`.

## Entrada mínima

El evaluador recibe un `EvaluationContext` conceptual:

```text
actors[]
  actorId
  team
  role
  combatType
  nature
  characterId
  characterGroupIds[]
  active/alive
  awakeningStage

loadouts[]
  equipment pieces
  accessory pieces
```

Para v0.1 todos los actores se consideran vivos salvo que el escenario indique lo contrario.

## Fase 1 — Resolver progresión / awakening

Antes de aplicar efectos se construye la versión activa de cada definición.

Operaciones soportadas:

- `ADD_EFFECT_GROUP`
- `REPLACE_EFFECT_GROUP`
- `REMOVE_EFFECT_GROUP`
- `PATCH_SKILL` (almacenado, no necesario para cálculo estático)

Ejemplo Natsu:

```text
BASE
+ AW1 => group:natsu_talent_awakening = AW1
+ AW2 => REPLACE group:natsu_talent_awakening por AW2
```

Ejemplo Shodai:

```text
AW1 => group:shodai_aw1 activo
AW2 => group:shodai_aw2 activo
AW3 => group:shodai_aw2 eliminado; AW1 permanece
```

## Fase 2 — Seleccionar efectos estáticos

Se evalúan automáticamente los efectos cuyo:

```text
trigger = ALWAYS
```

Los efectos `ON_SKILL`, `ON_ATTACKED`, etc. no se aplican al estado estático.

No se pierden: se conservan para `ScenarioEvaluator` y para la interfaz de información.

Una pasiva con:

```text
lifetime = WHILE_SOURCE_ACTIVE
```

está activa mientras la fuente siga activa/viva. No se trata como un buff temporal ni como algo que pueda limpiarse.

## Fase 3 — Resolver targets

Orden conceptual:

1. `side` (`SELF`, `ALLY`, `ENEMY`);
2. `include_self`;
3. filtros por `role`;
4. filtros por `nature`;
5. filtros por `combatType`;
6. `characterIds`;
7. `characterGroupIds`;
8. `isMainCharacter`;
9. estrategia `selection`.

### Selection soportado en StaticEvaluator v0.1

- `ALL`: soportado.
- `HIGHEST` / `LOWEST`: sólo si el ranking key puede resolverse con un snapshot disponible; si no, queda `UNRESOLVED`.
- `RANDOM`: no tiene un único resultado estático. Se registra como efecto condicional/no determinista y no se agrega a un actor concreto.

El evaluador nunca debe escoger aleatoriamente un target para fabricar un resultado estático.

## Fase 4 — Condiciones

Las condiciones deterministas conocidas pueden evaluarse.

Ejemplos:

```text
target.nature IN [FIRE, EARTH, THUNDER]
target.role == SUPPORT
source.active == true
```

Condiciones dependientes de un escenario (`HP_LOST`, `ATTACKER_HP`, etc.) no forman parte del estado estático normal y quedan pendientes del `ScenarioEvaluator`.

## Fase 5 — Piezas y bonuses de Equipment

Las stats propias de cada pieza equipada generan contribuciones directas.

Para un bonus de `N` piezas:

```text
effectiveStage(N) = stage máximo para el que existen al menos N piezas
                    de ese stage o superior.
```

Se activa una única variante de cada threshold (2/4/6), la de mayor stage alcanzable.

Los efectos `ALWAYS` del bonus entran en StaticEvaluator. Los `ON_SKILL`, etc. no.

## Fase 6 — Accessories

Cada pieza equipada aporta sus stats propias.

Un pair bonus se activa únicamente si están presentes los dos slots requeridos del mismo Accessory Set.

El full-set bonus se activa cuando se cumplen sus ocho piezas.

La progresión se resuelve con el mismo principio de stage mínimo suficiente que Equipment.

## Fase 7 — Ledger

Cada contribución conserva como mínimo:

```text
sourceId
sourceEffectId / sourcePieceId
targetActorId
statId
operation
value
stackingRule
capPolicy
```

Ejemplo:

```text
Target: ally_1
Stat: ATTACK
Operation: ADD_PERCENT_POINTS

+30  effect:natsu:allies_core
+20  effect:senju:chakra_pair
--------------------------------
+50 percentage points
```

## Buckets separados

No se mezclan operaciones diferentes sólo porque afectan al mismo stat.

Ejemplo:

```text
STRATEGY_ATTACK
  ADD_FLAT:            +86,500
  ADD_PERCENT_POINTS:  +15
```

El ledger puede mostrar ambas, pero no convertirlas en un único número final hasta conocer el orden/fórmula.

## Stacking

Reglas iniciales:

- `ADDITIVE`: sumar contribuciones dentro del mismo bucket/op.
- `MULTIPLY_CURRENT`: conservar como operación multiplicativa ordenada; no mezclar con puntos porcentuales.

El sistema debe poder ampliar las reglas sin modificar los objetos concretos del juego.

## Caps

Cada contribución conserva su `cap_policy`:

- `NORMAL_CAP`
- `CAN_EXCEED_CAP`

En v0.1 el ledger NO presupone la fórmula completa para resolver una mezcla de ambos tipos. Puede, por ejemplo, mostrar:

```text
CRIT
  +25 pp [CAN_EXCEED_CAP] — Senju Agility pair
  +25 pp [CAN_EXCEED_CAP] — Senju Power pair
```

El futuro `StatResolver` aplicará el cap correctamente cuando la regla esté confirmada.

## Enemy Attack Down vs Weaken Enemy Attack

Se mantienen separados.

### Enemy Attack Down
Una pasiva del tipo:

```text
Decreases all enemies' Attack by 30%
```

genera una contribución sobre el enemigo/aura correspondiente mientras la fuente siga activa.

### Weaken Enemy Attack
Es una stat defensiva del portador. Equipment/Accessories y textos del tipo:

```text
Immune to 10% enemy attack
```

pueden contribuir a `WEAKEN_ENEMY_ATTACK` del propio actor.

No deben fusionarse en el ledger aunque ambos participen más adelante en el daño efectivo recibido.

## Unknown formulas

Si una relación tiene `formula_status = UNKNOWN`, el evaluador debe marcar el valor final dependiente de ella como no resuelto, pero conservar las contribuciones conocidas.

Ejemplo:

```text
AGILITY +96,000
SPEED +86,500 flat
SPEED +118 pp

Final SPEED: UNRESOLVED_FORMULA
```

Esto es un resultado válido, no un error.

## Unresolved effects

Un resultado incluye una colección explícita:

```text
unresolvedEffects[]
```

Ejemplos:

- selector `HIGHEST GAME_DAMAGE` sin definición confirmada;
- selector aleatorio en estado estático;
- efecto marcado `calculation_support = NONE`;
- fórmula desconocida necesaria para producir un número final.

La interfaz debe poder mostrar estos límites al usuario.

## Resultado de v0.1

El objetivo inicial no es:

```text
Physical Attack final = 4,718,213
```

sino poder responder de forma reproducible:

```text
Esta build contiene estas contribuciones,
provenientes de estas fuentes,
activadas por estas condiciones,
y estas otras partes todavía no pueden resolverse.
```

Esa salida es suficiente para construir el catálogo, los builders manuales y la primera versión del cálculo estático sin inventar fórmulas del juego.

## M5B: unbound Equipment evaluation

Group pieces by set and independently resolve 2/4/6 to the highest recorded stage with at least that many pieces at that rank or higher. Static SELF effects reuse the existing evaluator; Ninja/formation filters remain unresolved without real context. The build summary additionally partitions by stacking and cap policy; multipliers remain individual, flat values never combine with percentages. Granted event effects carry their original actions and provenance but do not execute. ADR-021 and the M5B report contain examples and tested boundaries.

## Izanami accessories (ADR-022)

The set contributes static SELF percentages (CC Resistance, HP, defenses, Avoid Injury, Final Damage Reduction, Weaken Enemy Attack) and force/chakra/agility/power flats per stage; its Bond, Strong, Position Interchange and Chaotic Storm effects are `ON_SKILL` and stay excluded from static evaluation.

## M5C: unbound Accessory evaluation
Piece stats use each piece's own recorded stage. A pair needs its two canonical slots from one set and the 8-piece bonus needs all eight from one set. Their stage is the highest recorded bonus stage that every required piece meets (bounded by the lowest-stage required piece, as for Equipment); a set whose only stage is not in the BASE/Rn family (Senju `UNSPECIFIED`) matches by exact stage and is never ranked or mapped to BASE. Static SELF effects contribute, other context-dependent effects are retained as unresolved and event effects are granted without execution. ADR-023 and the M5C report list tested cases.

## M6: Ninja Build evaluation (ADR-028)

A Ninja Build has one real `Actor` and no formation. Its ledger is the concatenation of three sources, each row keeping its own provenance: the Ninja (`evaluate_static` over the talent resolved for the selected awakening, with the ability and awakening that define each effect), Equipment and Accessories (the manual builders' own evaluators, now with that Ninja as wearer so role, combat type and Nature selectors are checked against it). The Static Summary rule is unchanged and runs over the composed ledger: only compatible operation, stacking and cap groups are added; flat never meets percentage and multipliers stay individual. A test pins the composed totals to one `evaluate_static` run for the same actor and pieces.

With one actor: an effect whose selector includes this Ninja contributes to it (marked `shared_scope` when it also aims at others); an effect that needs other actors is `FORMATION_CONTEXT_REQUIRED`; triggers, chance, random/ranked/limited selection, non-static lifetimes and timing, Normal Attack and Skill actions and partial/unsupported support keep their existing reasons and are listed, not executed. The registered attributes of the Ninja are shown beside the contributions to the same stat and are never added to them. No final stat is produced: every stat the ledger touches is listed as not calculated with its reason.

## M8: Equipment Combination Generator (ADR-031)

The generator asks which complete loadouts satisfy criteria; it adds no rule. The total of a criterion is the Static Summary of the whole loadout (piece stats at each piece's stage plus the bonuses `select_set_bonuses` grants, in the standalone/unbound context), read per stat and contribution type: additive contributions of the same operation, stacking rule and cap policy are summed, flat never meets percentage, multipliers and unknown stacking are not queryable, and a criterion with no contribution in a loadout never matches. The solver pre-computes those primitives per candidate and per bonus and adds numbers; the canonical evaluator confirms every loadout it returns. Since M8.1 (ADR-032) the solver adds those numbers over aggregate states of the six slots instead of over concrete placements; the sums are added in the same order as M8 added them and `Comparator::holds` is unchanged.

## M9: Accessory Combination Generator (ADR-033, accepted and closed 2026-10-01)

The generator adds no rule. The pair bonus a pair grants is `select_pair_bonus` (the highest recorded bonus stage both pieces reach) and the full-set bonus is `select_full_bonus` (the highest recorded stage all eight pieces reach), the two functions `evaluate_accessory_build_for` itself calls; a criterion's total is the Static Summary of the loadout restricted to the chosen Contribution source (set bonuses only, or pieces plus bonuses). Pieces are added first piece then second piece in slot order, then the pair bonuses in family order and the full set, as the canonical ledger orders them. Only ACTIVE pairs are searched.

The accepted closed-card **Criteria · Profile 1** display reads the canonical outcomes already carried by the first Stage Profile representative, exclusively for the frozen query's criteria/source. It preserves formatted total, comparator/threshold, individual satisfaction (including misses in ANY) and absence of contribution. These values describe that profile in the existing listing order, not all profiles of a Structural Combination; React performs no sum, comparison, evaluation or recommendation. The closure adds no numeric/mechanical rule and preserves all previously validated solver semantics. See the [M9 report](27-milestone-9-status.md) for the accepted presentation contract.
