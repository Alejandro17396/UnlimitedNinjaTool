# ADR-025 — Normal Attack, resistance stats, the DoT contract and pack 0.6.0

Status: accepted 2026-09-29 after the user's visual review and closed with pack 0.6.0. Not a milestone. Nothing here executes combat: no ScenarioEvaluator, no dice, no extra rounds, no periodic damage.

## 1. Normal Attack is its own ability

Until now a ninja had one `talent`, `talent_awakenings[]` and `skills[]`. Otsutsuki Jigen's normal attack (Sealed Cauldron) is mechanically a full ability with eight effects, so it can be neither a second skill nor a talent effect.

`NinjaDefinition.normal_attack: Option<Box<Skill>>` (`normal_attack` in JSON) reuses the `Skill` shape (`id`, `name`, `original_text`, `effects`, optional `awakenings`), so nothing is duplicated. It is optional and never serialized when absent, so Natsu, Nezuko and Shodai and every existing document are unchanged (content schema stays 0.3, as when `rating` was added). The box only keeps `Content` small.

- Every effect of a normal attack uses the trigger `ON_NORMAL_ATTACK` (documented since the first domain model, unused until now). The JSON Schema enforces it; `resolution_timing` is `IMMEDIATE`.
- The static evaluator never applies them: like skill effects they are reported as inactive with the reason `NORMAL_ATTACK_SCENARIO` (skills keep `SKILL_SCENARIO`).
- Presentation adds a `Normal Attack` prose section between Talent (and its awakenings) and Skill, structured rows sourced `Normal Attack · <name> · Base`, and a `Normal attack` technical section only when present.
- No asset role was added for it; the skill preview GIF stays `SKILL_PREVIEW`.

## 2. Resistance stats and the historical normalization

The wording `Immune to X% …` was recorded three different ways. It is now normalized:

| Wording | Representation | Notes |
| --- | --- | --- |
| Immune to X% control rate | `stat:control_resistance` +X | Existing stat; alias `Immune to X% control rate` added. Shodai's 55% was an `ADD_IMMUNITY mechanic:control_rate` record and was corrected. |
| Immune to X% reflect rate / damage reflection | **`stat:reflect_resistance`** +X (`RATE_STAT`, no cap) | New stat with both wordings as aliases. Natsu (`mechanic:damage_reflection`) and Nezuko (`mechanic:reflect_rate`) used two IDs for the same quantitative resistance; both migrated. Not a Reflect Rate of the bearer. |
| Immune to X% attack reduction | **`stat:attack_reduction_resistance`** +X (`RATE_STAT`, no cap) | New stat: resistance against effects that reduce the bearer's own Attack. |
| Immune to super dodge, s-super dodge, death seed, poisonous wind, weakened state … | `ADD_IMMUNITY mechanic:*` without value | Absolute immunities stay immunities. |

**Weaken Enemy Attack is a different mechanic** and is untouched. `stat:weaken_enemy_attack` is a defensive stat of the bearer (its alias is `Immune to X% enemy attack`); Shodai's `Immune to 10% enemy attack` therefore stays on it. Attack Reduction Resistance is not Attack, Weaken Enemy Attack, Damage Reduction or Final Damage Reduction. `Decreases enemies' attack by X%` remains an ordinary `stat:attack` modification of the enemies (ADR-005).

Original prose (`original_text`) is never rewritten by this migration; only structured data changed. Natsu's and Nezuko's ledgers gain one `stat:reflect_resistance` +150 entry in place of the removed immunity record.

`stat:punch_rate` already existed (Natsu and Shodai use it). Jigen only reuses it (`Punch Rate −45` on enemies). Known semantics, recorded in the glossary: it relates to the mechanic that can grant an extra round to a compatible ally in the formation; it can be buffed and reduced; it can far exceed 100%; it has no known cap. The exact position rule is unknown and no extra-round logic exists.

## 3. Periodic damage contract (DoT)

`StatusMechanic::DamageOverTime` gains two optional fields:

- `basis: DamageBasis` (here `PRIMARY_ATTACK`), the stat the periodic damage scales from;
- `timing: DotTiming` (here `BEFORE_AFFECTED_ACTION`), when it becomes due (on the affected ninja's turn, before its action).

Only `status:incinerate` (alias Burn) declares them. Other DoT statuses are not back-filled. The coefficient is the application's `magnitude`; a status with a DoT `basis` requires an explicit magnitude (`Missing coefficient …` at validation). Sealed Cauldron applies `APPLY_STATUS status:incinerate`, 2 rounds, `magnitude: 70`, with no `chance` and no `chance_scope`: the 70% is a coefficient, never a probability.

**Deliberately not modelled.** The registry preserves identity, duration, basis, coefficient and timing only. `bypasses: []` is a list of what is recorded to ignore mitigation, not a mitigation model. Defense, shields and DoT-specific protections intervene, but the formula is not defined and is pending ScenarioEvaluator. Nothing computes periodic damage.

## 4. Jigen's data conventions

- `ninja:otsutsuki_jigen`, `SR`, `Other`, `NARUTO`, Taijutsu Assaulter. The Stats Card labels the Power display slot HP: it is stored in `power`, without a conversion formula (same as Natsu). The card biography is not recorded.
- `original_text` keeps the supplied sentences verbatim, only without the Markdown list markers; grammar and wording are not corrected. Normalization lives in `effects[]`.
- Dispel after being attacked and the Superarmor of the normal attack both use `chance_scope: PER_ACTIVATION`, one roll per activation, as confirmed by the user.
- Bond and Corrosion carry no explicit magnitude (registry defaults); Wind Release carries an explicit 10 (`Wind Escape` was already its alias).
- **Hashirama & Madara** is one ninja. The Wedge·Absorption effect targets `character_ids: ["ninja:hashirama_madara"]`. The ID is reserved for a future entity that is not in the catalogue yet; validation does not resolve `character_ids` and nothing looks it up by name. It is recorded as an editorial note. `label()` will show it without the `&`, which was accepted.

## 5. Assets in 0.6.0 and their integrity

- 57 approved files are registered (24 Equipment, 24 Accessories, 9 ninja assets). New AssetIds are `asset:equipment:<set>:<piece>` and `asset:accessory:<set>:<slot>` (Izanami exists as both); ninjas use short names (`asset:nezuko:*`, `asset:shodai:*`, `asset:jigen:*`). Piece images belong to the stable piece, shared by every stage. Destinations use normalized names, for example `images/equipment/izanami-kunai.jpg`, `images/ninjas/jigen-skill.gif`.
- The batch was copied byte for byte from the reviewed folder, hashes checked before and after. No legacy image was registered or moved.
- **Senju correction.** The eight Senju files were WebP data named `.jpg` and declared `image/jpeg`. They were renamed to `.webp` (bytes identical), `relative_path` and `media_type` were fixed, and the eight AssetIds and EntityAssetRefs were kept. The renderer already accepts WebP.
- Totals: 68 AssetDefinitions and 68 EntityAssetRefs.
- `bundle.resources` stays an explicit source → target list, one entry per registered asset. Tauri accepts folders and globs, but `tauri-build` only emits `rerun-if-changed` for files that already matched, so a new file under a glob would not trigger a rebuild and would silently not be copied; a folder walk would also package the unregistered legacy images.
- A permanent test (`src-tauri/src/integrity.rs`, no new dependencies, a small local SHA-256 checked against published vectors) asserts: every registered asset has a file; the file signature agrees with `media_type` and the extension; the Tauri resources equal exactly the registered assets (explicit, no glob, sources exist); `entity_id + role` pairs are unique and entities valid; registered bytes equal the reviewed SHA-256 table; Senju is real WebP with its original ids.

## 6. Pack 0.6.0 and the upgrade path

The reference pack is 0.6.0: eleven definitions (four ninjas), 68 assets. Pack 0.5.0 is frozen as `src-tauri/fixtures/reference-0.5.0.json` (taken from the tree before any 0.6.0 change) and the existing bounded repair (ADR-018/019/020/022) accepts it: only a database whose definitions, stats and assets equal an archived pack is upgraded, after a consistent `catalogue-before-m4-1-*.sqlite` backup and a full transactional import; a modified, custom or newer database is preserved; a failed backup leaves everything untouched. Earlier archived packs jump straight to 0.6.0. No asset-only update path was created.

Because the archived 0.5.0 assets are compared exactly, a database that is not the shipped 0.5.0 pack keeps pointing at the old `senju-*.jpg` names and would show placeholders for them; that is the same trade-off as every previous custom-catalogue preservation.

## Deferred

ScenarioEvaluator, dice, periodic damage, mitigation formulas, extra-round logic, Hashirama & Madara as a catalogue entity, biographies, and an asset role for normal attacks.
