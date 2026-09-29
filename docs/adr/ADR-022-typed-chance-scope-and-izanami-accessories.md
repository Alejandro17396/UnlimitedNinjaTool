# ADR-022 — Typed chance granularity, Izanami accessories and the 0.5.0 reference pack

Status: accepted 2026-09-29 after the user's visual review (not a milestone; no M5C work started).

## Typed chance granularity

`domain::ChanceScope { PerActivation, PerTarget }` (JSON `PER_ACTIVATION` / `PER_TARGET`) becomes an optional typed field of `Effect`, next to `chance`. It was previously an untyped extra field that only the JSON Schema knew.

- `PER_ACTIVATION`: one roll per activation; on success the effect applies to every selected target.
- `PER_TARGET`: one independent roll for each selected, eligible target. `selection: ALL` and `include_self` only define the candidate set; they never imply a single group roll.
- The field is optional and never defaulted. The schema (unchanged) already requires `chance` whenever `chance_scope` is present; effects without a chance must not carry a scope, and unknown scopes are rejected.
- No data migration was needed: the five confirmed Guren effects already declared `PER_ACTIVATION` and now deserialize into the typed field. Nezuko and Shodai chance effects have no confirmed granularity and deliberately stay unscoped (ADR-020: no default rule is imposed).
- Nothing rolls dice. The static evaluator still treats every `ON_SKILL` effect as excluded; ScenarioEvaluator remains deferred.

Presentation: the Structured Effects / Conditional Effects Chance cell reads `40% · per target` or `40% · per activation`; unscoped chances stay `40%`. The Overview keeps relying on `display_text`.

## Izanami accessories (BASE and R1)

`accessory_set:izanami` is new catalogue data with two independent snapshots. BASE is the primary snapshot; R1 is a variant with its own piece stats, four pair bonuses and its own 8-piece bonus (identical in text to BASE but recorded explicitly, with its own `source_text`). No R2 exists and none is inferred.

- Piece stats: BASE 68000 Force/Chakra/Agility and 680000 Power; R1 69500 and 695000. The R1 Discord screenshot kept the BASE header values by mistake. The mechanical R1 values were verified in game by the user and are what the data records.
- That discrepancy is preserved as provenance, never as a rewritten source: `AccessoryVariant` gains optional `editorial_notes` (schema and domain; read model `VariantDto.editorial_notes`; shown as an "Editorial notes" block on the R1 variant). Every R1 bonus also carries a `piece_stats` note explaining that the screenshot's bonus text is valid while its header stats are stale. R1 `source_text` is the literal capture.
- Bond State (20%) and Strong State (20%) use `PER_TARGET`, chance 40, `ALLY / ALL`, `include_self`, `ON_SKILL` / `AFTER_SKILL`, 2 rounds. The explicit magnitude 20 overrides Bond's registry default 35; Strong has no default, so it must be explicit. Position Interchange applies to SELF without a chance. Chaotic Storm (20%) applies to `ENEMY` role `ASSAULTER` with no chance and no scope; its explicit 20 is kept although it equals the default. Removal stays the registry's `UNCLEANSABLE`; no per-application override.
- Static parts are `ALWAYS` SELF contributions: CC Resistance (`stat:control_resistance`), HP, Strategy/Physical Defense, Avoid Injury, Final Damage Reduction (`stat:final_damage_reduction`) and Weaken Enemy Attack.
- Eligibility of dead, removed or inactive allies is unconfirmed and left to ScenarioEvaluator. No rule was invented; it is noted on the affected bonuses.
- Images: placeholders only; no assets were registered.

Stat aliases: `Damage taken reduction` is registered on `stat:final_damage_reduction`; the straight-apostrophe wording of the CC Resistance phrase is registered next to the existing typographic one. Aliases are documentation/identity data; no wording is parsed heuristically.

## Pack 0.5.0 and upgrade

The reference pack is now 0.5.0 (ten definitions, eleven assets). Current 0.4.0 content is frozen as `src-tauri/fixtures/reference-0.4.0.json`, and the existing bounded repair (ADR-018/019/020) extends to it: only a database whose definitions, stats and assets equal the archived 0.4.0 pack is upgraded, after a consistent `catalogue-before-m4-1-*.sqlite` backup and a full transactional import. Custom, modified or newer packs are preserved untouched. This is the same non-destructive mechanism as 0.1.0-0.3.0; nothing different or destructive was introduced (there are still no user tables). A dry run on a copy of the real 0.4.0 user database upgraded it to 0.5.0 with a backup; the original was not touched.

## Deferred

ScenarioEvaluator, dice rolls, target eligibility, Accessory Builder, image assets, R2 for this set and any generalization of `PER_TARGET` beyond the sets where it is confirmed.
