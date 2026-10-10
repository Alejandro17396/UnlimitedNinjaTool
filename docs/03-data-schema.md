# 03 — Data Schema v0.2

Catalogue assets are described separately by `schemas/assets.schema.json` (version 0.1), with generic media metadata and explicit entity/role/asset references. See ADR-014 and `10-assets-and-persistence.md`. The current reader accepts content 0.3 and 0.4; see the catalogue-refinement section below.

El JSON Schema ejecutable está en `../schemas/content.schema.json`.

## IDs
Ejemplos:
- `ninja:natsu_dragneel`
- `equipment_set:yin_yang`
- `accessory_set:senju`
- `accessory_piece:senju_headband`
- `status:pyroblast`
- `stat:damage_rate`

## Stats
`data/reference/stats.json` usa una taxonomía neutral (`ATTRIBUTE`, `COMBAT_STAT`, `RATE_STAT`, etc.) en lugar de asumir “base” y “derived”.

Las dependencias conocidas se guardan por separado como relaciones `CONTRIBUTES_TO`; su existencia no presupone una fórmula conocida ni impide modificaciones directas del stat destino.

## Accessory slots
`data/reference/accessory_slots.json` define los ocho slots canónicos y su familia:

```text
HEADBAND + NECKLACE   -> FORCE
PENDANT + AMULET      -> CHAKRA
BANGLE + BRACELET     -> AGILITY
GLOVES + RING         -> POWER
```

Cada `AccessoryPiece` tiene `name`, `slot`, `attribute_family` y `stats`. Los pair bonuses guardan `required_slots` en vez de depender de posiciones genéricas `FORCE_1/FORCE_2`.

## Effect mínimo

Declarative CC adds optional `Effect.cc_attempt` and `Skill.cc_choice_groups`, reusing
`APPLY_STATUS` rather than introducing a second application list. The new descriptor
separates RATE_BASED points, DIRECT and UNKNOWN from the existing activation proc;
choice pairs are independent 50/50 selections per activation. Legacy packs remain
readable. See [Hito A contract and regeneration](reports/2026-10-09-cc-hito-a-implementacion.md).
```json
{
  "id": "effect:example",
  "trigger": "ALWAYS",
  "resolution_timing": "IMMEDIATE",
  "lifetime": {"type": "WHILE_SOURCE_ACTIVE"},
  "target": {"side": "ALLY", "selection": "ALL"},
  "conditions": [],
  "actions": [
    {
      "type": "MODIFY_STAT",
      "stat_id": "stat:attack",
      "operation": "ADD_PERCENT_POINTS",
      "value": 30
    }
  ],
  "calculation_support": "FULL"
}
```

## Progression
Los stages no se congelan todavía. Los fixtures usan `BASE`, `AW1`, `AW2`, `AW3`, `R1`, `R2`, etc.

Si la etapa de una captura no está confirmada se usa `UNSPECIFIED`; no se inventa `BASE`.

## calculation_support
- `FULL`
- `PARTIAL`
- `NONE`

Permite introducir contenido antes de implementar toda su mecánica.

## source_text
Campo histórico opcional para auditoría. En los fixtures actuales contiene notas de interpretación, no la descripción original completa; no es semántica ejecutable.


## Milestone 4: original text and catalogue metadata

ADR-017 adds optional `original_text: {text, language, provenance}` independently to Talent, Skill and each Talent/Skill Awakening. Text must be nonblank, language nonempty and valid, and provenance nonblank. React renders it as literal text, never reconstructs it from actions. Existing `source_text` notes remain separate.

Ninja definitions optionally contain `base_attributes` with Force/Chakra/Agility/Power value and growth pairs (nonnegative numbers), `rating`, and `catalog_source`. These are recorded catalogue data, not calculated HUD values. Catalog Source is unrelated to a mechanical ledger Source. Natsu's user-supplied Power remains Power; the screenshot's HP label does not establish a conversion formula.

These additive fields preserve content schema version 0.3 and existing documents. Catalogue pack 0.2.0 includes the enriched five documents and the explicit asset manifest. SQLite stores documents and references through its existing migration, with no media bytes or inferred filename relationships.

## Catalogue refinement: content 0.4

Equipment/accessory bonus variants have optional `source_text` independent from `effects`. Set definitions accept additional explicit `variants` with `stage`, complete `piece_stats: [{piece_id, stats}]`, and stage-specific bonuses. Existing top-level pieces/bonuses remain the source snapshot; stable piece identity and media references are shared. Missing stage data never falls back to another stage. Both Equipment and Accessories use this contract; R1 requires actual recorded data before it appears. See [ADR-019](adr/ADR-019-set-catalogue-variants-and-original-bonuses.md). Pack 0.3.0 uses this extension; no SQLite migration is needed.

## Milestone 5A additive contracts

SetBonus and PairBonus add optional nonblank display_text and typed editorial_notes (field/source/validation/note). source_text remains literal even when incorrect. Stats document adds optional statuses with identity, aliases, removal policy, default magnitude and typed composition. Pack version is 0.4.0; content reader retains 0.3/0.4 compatibility.

APPLY_STATUS validates identity, positive duration and optional nonnegative magnitude. DEAL_DAMAGE validates basis, nonnegative percentage coefficient and NORMAL/PIERCE category. CURRENT_HP means absolute current HP. Effects can record chance_scope PER_ACTIVATION/PER_TARGET. AFTER_ATTACK_ACTION requires ON_ATTACKED, PER_ATTACK_ACTION and requires_source_alive=true. AFTER_SKILL requires ON_SKILL. See ADR-020.

## Custom status help (2026-10-10)

The stats document accepts optional `StatusDefinition.help` with `category`,
`description`, optional `icon_asset_id` and optional `builtin_icon` for the retained
original help image. Original status edits preserve their mechanics and control
function. Existing identity, aliases, removal policy
and `default_magnitude` fields remain the source of truth. `{value}` in help text uses
the explicit application magnitude, including zero, or the default when absent.
Custom statuses authored in GDM use stable `status:custom_` IDs and initially carry no
mechanics or control function. APPLY_STATUS can reference them with calculation
support NONE. Icons reference the existing asset manifest. No content schema bump or
SQLite migration is required. See [status management](reports/2026-10-10-custom-status-management.md).

## M5B: build request/result (not catalogue content)

The IPC request is `{loadout: {weapon, armor, headband, cloak, boots, belt}}`; each field is null or `{set_id, piece_id, stage}`. Unknown fields and invalid catalogue references/stages/slots are rejected. The application result includes equipped pieces, active_bonuses, summary, ledger, conditional_effects and raw engine data. Summary ledger_indices preserve provenance. No content schema version, pack version, SQL migration or saved-build schema changes. See ADR-021.

## Chance scope and accessory variant notes (pack 0.5.0)

`chance_scope` (`PER_ACTIVATION`/`PER_TARGET`) requires `chance` and now maps to a typed Rust field. Accessory variants accept optional `editorial_notes` (field/source/validation/note). Pack version is 0.5.0; content reader compatibility is unchanged. See ADR-022.

## M5C: accessory build request/result (not catalogue content)
The IPC request is `{loadout: {headband, necklace, pendant, amulet, bangle, bracelet, gloves, ring}}`; each field is null or `{set_id, piece_id, stage}`. Unknown fields and invalid references, slots or stages are rejected. The result includes equipped pieces, the four `pairs` and the `full_set` status (state, set, effective stage, chosen bonus, reason), active_bonuses, summary, ledger, conditional_effects and raw engine data. No content schema, pack version or SQL migration changes. See ADR-023.

## M5C.1: preview DTOs (not catalogue content)
Both options DTOs gain `sets` (recorded bonuses per set and stage for the Library preview) and accessory options gain `pair_family`. Both build DTOs gain `previews`: one entry per equipped piece with `contribution`, an optional `set_progress` (Equipment) and `bonuses` rows carrying `state` (`ACTIVE`, `INCOMPLETE`, `BLOCKED`, `UNAVAILABLE`), `current`/`required`, `effective_stage`, `active` and `potential`. Additive only; the engine result exposes the same data as `piece_previews`. See ADR-024.

## Pack 0.6.0 additive contracts (ADR-025)

- `ninja_definition.normal_attack`: optional object with `id`, `name`, `effects[]` (at least one; every effect `trigger` must be `ON_NORMAL_ATTACK`, validated by the Effect schema), optional `original_text` and `awakenings`. The content schema version stays 0.3 (additive optional field, like `rating`). It is boxed in the domain and omitted when absent.
- `DAMAGE_OVER_TIME` status mechanics gain optional `basis` (`PRIMARY_ATTACK`, `PHYSICAL_ATTACK`, `STRATEGY_ATTACK`) and `timing` (`BEFORE_AFFECTED_ACTION`). Only `status:incinerate` declares them; other DoTs are unchanged. An `APPLY_STATUS` of a status whose DoT declares a `basis` must carry an explicit `magnitude` (the coefficient), otherwise validation fails with `Missing coefficient`.
- New stats `stat:reflect_resistance` and `stat:attack_reduction_resistance` (`RATE_STAT`, no cap) and the alias `Immune to X% control rate` on `stat:control_resistance`.
- Effect targets may carry `character_ids` (unchanged contract; documented use for a reserved future character).
