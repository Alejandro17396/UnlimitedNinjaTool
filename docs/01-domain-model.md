# 01 — Domain Model v0.3

## Catalogue assets (Milestone 2A)

`AssetDefinition` describes a generic external media file by stable `AssetId`, relative path and MIME type. `EntityAssetRef` explicitly joins an entity ID, an `AssetRole` and an asset ID. A separate manifest contains those records: ninja roles include PORTRAIT/STATS_CARD/SKILL_PREVIEW and individual equipment/accessory pieces use ITEM_IMAGE. Multiple references and GIF/video metadata are supported; no relationship is inferred from filenames. See ADR-014. This metadata does not affect the Static Evaluator.

## Definition vs Configuration
- `NinjaDefinition`: dato canónico.
- `ProfileNinja`: estado persistente del ninja en un perfil (naturaleza, awakening, etc.).
- `NinjaBuild`: ProfileNinja + Equipment + Accessories.
- `Formation`: Main Character + 4 Special Ninjas. **Formation Builder v1 (M11, ADR-036) narrows this:** the editable `ManualFormation` holds up to four `FormationMember { member_id, build: ManualNinjaBuild }`; the Main is informative and locked, is not a member, has no build, creates no `Actor` and is neither source nor recipient (it reserves an Assaulter place). `Actor.is_main_character` and the `is_main_character` selector keep existing but no Formation Builder actor sets them. Capacities of the editable positions: total <= 4, Support <= 3, Assaulter <= 2, Vanguard <= 1; a `character_id` at most once.

Los nombres visibles no son IDs.

## Roles y tipos
Roles: `VANGUARD`, `ASSAULTER`, `SUPPORT`.

Tipos: `TAIJUTSU`, `NINJUTSU`, `GENJUTSU`.

Compatibilidad de arma actual:
- Taijutsu: Kunai o Shuriken.
- Ninjutsu: Kunai o Shuriken.
- Genjutsu: Scroll.

## Nature
No pertenece a `NinjaDefinition`. Vive en `ProfileNinja` porque el jugador puede asignarla a un ninja aunque no esté en formación.

Valores: `NONE`, `FIRE`, `WATER`, `EARTH`, `WIND`, `THUNDER`.

`NONE` es mecánico, no dato desconocido.

## Modelo neutral de stats
No se presupone que exista una jerarquía técnica “base -> derivado” en el código interno del juego. Se distinguen stats diferentes y se registran relaciones conocidas entre ellos.

### Attributes
- `FORCE`
- `CHAKRA`
- `AGILITY`
- `POWER`

### Combat stats
- `PHYSICAL_ATTACK`
- `STRATEGY_ATTACK`
- `PHYSICAL_DEFENSE`
- `STRATEGY_DEFENSE`
- `SPEED`
- `HP`

Relaciones conocidas, con fórmula aún desconocida:
```text
FORCE   -> contributes to Physical Attack / Physical Defense
CHAKRA  -> contributes to Strategy Attack / Strategy Defense
AGILITY -> contributes to Speed
POWER   -> contributes to HP
```

Esto NO implica que Physical Attack, Speed o HP sólo puedan obtenerse a partir del atributo relacionado. Equipment y otros efectos pueden modificarlos directamente, y existen multiplicadores/porcentajes adicionales.

`Power +470k` y `HP +30%` son mecanismos distintos aunque ambos terminen influyendo en la vida final. `Agility` y `Speed` también son stats distintos.

Todos los ninjas poseen internamente Physical Attack y Strategy Attack, además de ambas defensas. El HUD suele mostrar sólo el ataque principal:
- Taijutsu/Ninjutsu: Physical Attack.
- Genjutsu: Strategy Attack.

Las fórmulas exactas siguen abiertas; el sistema debe poder almacenar y desglosar contribuciones aunque todavía no pueda calcular el valor final del HUD.

## Equipment
Un set define hasta 8 piezas potenciales: Kunai, Shuriken, Scroll, Armor, Headband, Cloak, Boots y Belt.

Una build usa 6: una arma compatible + las cinco piezas no-arma.

Equipment puede aportar directamente Physical/Strategy Attack, Physical/Strategy Defense y Speed. Belt puede aportar `POWER`.

Bonuses: 2/4/6 piezas.

La progresión se guarda por pieza. Para un bonus de N piezas, se usa la variante más alta para la que existan al menos N piezas en ese stage o superior.

## Accessories
Los ocho slots canónicos son:
- `HEADBAND` + `NECKLACE` -> FORCE
- `PENDANT` + `AMULET` -> CHAKRA
- `BANGLE` + `BRACELET` -> AGILITY
- `GLOVES` + `RING` -> POWER

Cada pieza tiene nombre propio del set, por ejemplo `Senju Headband` o `Radiance Ring`. No se modelan como `FORCE_1`, `FORCE_2`, etc.

Las piezas suelen aportar el Attribute correspondiente. El bonus de pareja exige los dos slots concretos del mismo Accessory Set. Algunos sets tienen además bonus global de 8 piezas.

Equipment y Accessories siguen siendo entidades de dominio separadas, aunque puedan compartir nombres visibles como Headband.

## Awakenings
Operaciones mínimas:
- `ADD_EFFECT_GROUP`
- `REMOVE_EFFECT_GROUP`
- `REPLACE_EFFECT_GROUP`
- `PATCH_SKILL`

Casos:
- Natsu AW2 reemplaza AW1.
- Shodai AW3 cancela AW2 sin borrar AW1.
- Una Skill Awakening puede modificar target y growth sin reemplazar toda la skill.

## Effects
Estructura:
```text
Effect
  id
  trigger
  resolutionTiming
  lifetime
  target
  conditions[]
  chance?
  actions[]
  calculationSupport
  sourceText?
```

Triggers iniciales: `ALWAYS`, `ON_SKILL`, `ON_ATTACKED`, `ON_NORMAL_ATTACK`, `ON_ALLY_DEATH`, `ON_SELF_DEATH`.

`resolutionTiming` se separa del trigger porque `ON_ATTACKED` puede resolverse tras el daño.

## Lifetime vs removability
Una aura pasiva que existe mientras la fuente está activa:
```text
lifetime = WHILE_SOURCE_ACTIVE
```
No es un buff “uncleansable”. Al morir o dejar de estar activa la fuente, desaparece la contribución.

Un estado temporal:
```text
lifetime = TIMED
duration = N
```

`RemovalPolicy`: `DEFAULT`, `CLEANSABLE`, `UNCLEANSABLE`, `UNDISPELLABLE`, `SPECIAL`.

## Targets
Selector componible con:
- side;
- includeSelf;
- roles;
- natures;
- combatTypes;
- characterIds;
- characterGroupIds;
- isMainCharacter;
- quantity;
- selection (`ALL`, `RANDOM`, `HIGHEST`, `LOWEST`);
- rankingKey.

Los grupos como “Naruto allies” o “Jinchuriki” son listas explícitas de IDs, no inferencias por nombre.

## Actions
Iniciales:
- `MODIFY_STAT`
- `APPLY_STATUS`
- `ADD_IMMUNITY`
- `CLEANSE_DEBUFFS`
- `DISPEL_BUFFS`
- `HEAL`
- `RESTORE_FURY`
- `DEAL_DAMAGE`
- `LOSE_HP`

## Enemy Attack Down vs Weaken Enemy Attack
Son mecánicas distintas.

`Decreases all enemies' Attack by X%` modifica a los enemigos mientras la fuente/aura permanezca activa.

`Weaken enemy's ATK +X%` es un stat defensivo del portador. `Immune to X% enemy attack`, según la mecánica confirmada, aporta a esa misma familia defensiva del portador.

## Stacking
Por defecto muchas pasivas usan suma aditiva, pero el modelo admite:
- `ADD_FLAT`
- `ADD_PERCENT_POINTS`
- `REDUCE_PERCENT_POINTS`
- `MULTIPLY_CURRENT`

Esto permite representar estados/debuffs multiplicativos sin fingir que todos los +X% funcionan igual.

## Caps
Crit, Block y S.Attack: cap normal conocido de 90%.

Un modificador puede usar:
- `NORMAL_CAP`
- `CAN_EXCEED_CAP`

La fórmula exacta de interacción sigue abierta.

## Scenario Evaluator
Tres niveles:
1. StaticEvaluator: pasivas/ALWAYS, todos vivos.
2. ScenarioEvaluator: after skill, after attacked, X% HP lost, fuente muerta, pequeñas colas de eventos.
3. CombatSimulator: fuera del objetivo inicial.

Warrior Sakura muestra la necesidad de una cola corta:
`SKILL_START -> LOSE_HP -> thresholds -> reactions -> skill resolution -> AFTER_SKILL`.

## Trazabilidad
Todo resultado debe desglosar su procedencia. Los datos interpretados conservan `source_text` cuando sea útil.

## Recorded set variants (catalogue refinement)

`EquipmentVariant` and `AccessoryVariant` add stage-specific stats keyed by stable PieceId and their own bonuses. `SetBonus.source_text` and `PairBonus.source_text` preserve original prose independently from effects. The original top-level source snapshot remains readable. Only recorded stages can supply piece stats; no R1 interpolation. See ADR-019 for validation and compatibility.

## Milestone 5A: catalogue mechanics

See ADR-020 for typed StatusDefinition/StatusApplication/DamageAction and separate source/display/editorial data. Status behavior comes from composition, not names. Explicit magnitude overrides default; unnamed temporary buffs carry CLEANSABLE. Radiance ranks absolute CURRENT_HP. ON_SKILL/AFTER_SKILL waits for complete skill resolution. Guren ON_ATTACKED/AFTER_ATTACK_ACTION reacts once after the entire attacking action, including multihit, and only if the wearer survives. Collective chance is PER_ACTIVATION for the validated fixtures, not a universal default.

## M5B: temporary manual Equipment loadout

`ManualEquipmentLoadout` has six optional named slots. Each `EquipmentSelection` keeps set_id, piece_id and stage. The referenced catalogue piece determines weapon kind; Rust validates that it belongs to the selected slot and that exact stage data exists. Empty slots are valid while editing. No Ninja or persistence entity is implied. See ADR-021 for the reusable result/provenance and context boundaries.

## Chance granularity (ADR-022)

`Effect.chance_scope` is a typed optional `ChanceScope`: `PER_ACTIVATION` (one roll per activation, then all selected targets) or `PER_TARGET` (one independent roll per selected eligible target). It exists only together with `chance`, is never defaulted, and never inferred from `selection: ALL`. `AccessoryVariant` also carries optional `editorial_notes` for stage-level provenance (e.g. a stale source image).

## M5C: temporary manual Accessory loadout
`ManualAccessoryLoadout` has eight optional named slots (Headband, Necklace, Pendant, Amulet, Bangle, Bracelet, Gloves, Ring); each `AccessorySelection` keeps set_id, piece_id and stage. `ACCESSORY_PAIRS` names the four canonical pairs and their family (Force, Chakra, Agility, Power). Rust validates that the piece belongs to the set and slot and that the stage is recorded. Empty slots are valid while editing. No Ninja, Equipment or persistence entity is implied. See ADR-023.

## Normal Attack (pack 0.6.0, ADR-025)

A ninja has a `talent`, `talent_awakenings[]`, an optional **`normal_attack`** and `skills[]`. `normal_attack` (`NinjaDefinition.normal_attack: Option<Box<Skill>>`) exists for ninjas whose normal attack is mechanically a full ability with effects of its own (Otsutsuki Jigen's Sealed Cauldron); it reuses the `Skill` shape and is never merged into `skills[]`. Its effects use the trigger `ON_NORMAL_ATTACK` (`resolution_timing` `IMMEDIATE`), enforced by the JSON Schema. The static evaluator does not execute them: like skill effects they are reported inactive, with the reason `NORMAL_ATTACK_SCENARIO`. Ninjas with a plain normal attack simply omit the field; nothing is invented for them. No asset role exists for it.

The five ability concepts are therefore: `TALENT` (`talent`), `TALENT_AWAKENING` (`talent_awakenings[]`), `NORMAL_ATTACK` (`normal_attack`), `SKILL` (`skills[]`) and skill awakenings (`PATCH_SKILL`).

Effect targets may name a single future character with `character_ids: ["ninja:hashirama_madara"]`. `character_ids` is not validated against the catalogue and is never resolved by name; the ID is reserved for a ninja that does not exist yet.

## M5E: Saved Equipment and Accessory Loadouts

`SavedEquipmentLoadout` (`SavedLoadout<ManualEquipmentLoadout>`) and `SavedAccessoryLoadout` (`SavedLoadout<ManualAccessoryLoadout>`) are user-owned configuration, two distinct concepts that share infrastructure. A saved loadout has an opaque local `SavedLoadoutId`, a trimmed non-empty (repeatable) name, `created_at`/`updated_at` (RFC 3339 UTC) and the manual selections: `set_id`, `piece_id` and `stage` per occupied slot, by value. It stores no stats, bonuses, images or text, and it is never catalogue content, an `EntityAssetRef` or pack data. At least one slot must be occupied; complete means all slots, partial means some (derived, not stored). Applying copies the selections into a draft (no live link, whole draft replaced, empty slots stay empty); a stored selection the catalogue cannot reproduce keeps the loadout intact and flagged, and blocks Apply. A future `SavedNinjaBuild` is a different concept and will copy, not reference, these loadouts. See ADR-027.

## M6: Ninja Build (ADR-028)

`ManualNinjaBuild { profile: ProfileNinja, equipment: ManualEquipmentLoadout, accessories: ManualAccessoryLoadout }` is the temporary single-Ninja draft. `ProfileNinja { character_id, nature, awakening_stage }` (reused from the original model; `character_id` is the identity an `Actor` and an effect's `character_ids` use) holds only the user's choices: which Ninja, the Nature the build assigns (`NONE` is mechanical) and the awakening (`BASE` means none). Definition data stays in `NinjaDefinition`. A Ninja is mandatory. The loadouts are the M5B/M5C structures by value; the draft is never catalogue content and is only persisted by an explicit Save Ninja. `SavedNinjaBuild { id, name, created_at, updated_at, build: ManualNinjaBuild }` (ADR-029) is that copy: user data stored by value (the Ninja id, Nature, awakening stage and each slot's set, piece and stage), never a reference to a Saved Loadout and never catalogue content.

One `Actor` is built from a definition and its profile by `engine::ninja_build::ninja_actor`: identity, role, combat type (unknown stays unknown), Nature, one team, active and alive; no groups, no main-character flag, no allies or enemies. Weapon compatibility is one rule (`engine::weapon_compatibility`): Taijutsu/Ninjutsu use Kunai or Shuriken, Genjutsu uses Scroll, an unknown combat type resolves nothing. An incompatible weapon is reported and kept, never replaced. Partial loadouts are valid; an issue makes the build `Needs attention`. Every enumeration has `ALL` (declaration order).
