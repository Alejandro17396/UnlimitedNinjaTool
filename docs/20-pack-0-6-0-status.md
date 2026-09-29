# 20 — Pack 0.6.0 status (accepted and closed)

Status: **implemented, validated, accepted by the user after visual review and closed on 2026-09-29** (`feat(catalogue): close pack 0.6.0 with Jigen, Normal Attack and real assets`). Pack 0.6.0 is not a milestone. Design and decisions: [ADR-025](adr/ADR-025-normal-attack-resistance-stats-dot-contract-and-pack-0-6-0.md). Nothing here executes combat: no ScenarioEvaluator, dice, extra rounds or periodic damage.

## What the pack contains

| Area | Result |
| --- | --- |
| Definitions | 11 (four ninjas, three Equipment sets, four Accessory sets). New: `ninja:otsutsuki_jigen`. |
| Assets | **68 AssetDefinitions / 68 EntityAssetRefs** (was 11 / 11): 3 Natsu, 8 Senju, 24 Equipment, 24 Accessories, 9 ninja assets (Nezuko, Shodai, Jigen). |
| New domain surface | `NinjaDefinition.normal_attack: Option<Box<Skill>>` (trigger `ON_NORMAL_ATTACK`); `DAMAGE_OVER_TIME` optional `basis` and `timing`; presentation section `Normal Attack`. |
| New stats | `stat:reflect_resistance`, `stat:attack_reduction_resistance` (`RATE_STAT`, no cap). Alias `Immune to X% control rate` on `stat:control_resistance`. No new status (Wind Escape was already an alias). |
| Repair | 0.5.0 frozen as `src-tauri/fixtures/reference-0.5.0.json`; exact 0.5.0 (or older archived) catalogues upgrade to 0.6.0 after a consistent backup. No asset-only path. |

## Otsutsuki Jigen

`ninja:otsutsuki_jigen`, Taijutsu Assaulter, NARUTO, SR, Source Other; Force 44000/44, Chakra 22000/22, Agility 42000/42, Power 420000/42 (the card's HP slot). Talent Pupil Technique (7 effects, incl. the ON_ATTACKED cleanse and the 30% `PER_ACTIVATION` dispel), Talent Awakening 1 Wedge·Absorption (`character_ids: ["ninja:hashirama_madara"]`, reserved future entity, not created), normal attack Sealed Cauldron (`normal_attack:jigen_sealed_cauldron`, 8 effects: damage 100, Pierce 80, Incinerate 70 without chance, heal, Superarmor 50% `PER_ACTIVATION` for ally Assaulters incl. self, Upwind, Weakened ×2, Fury 30 for allies) and skill Wedge·Mahakala (9 effects). `original_text` is the supplied text without list markers. No biography.

## Existing ninjas

- **Nezuko** (Genjutsu Support): Force 22000/22, Chakra 43000/43, Agility 43000/43, Power 420000/42, SR, Other. Notes updated to record the Stats Card provenance.
- **Shodai** (Assaulter): combat type Taijutsu; Force 42000/42, Chakra 20000/20, Agility 38000/38, Power 500000/50, SR, Other. Name `Shodai Hokage` and the uncertain skill name are unchanged. Control Resistance corrected: `ADD_IMMUNITY mechanic:control_rate 55` → `MODIFY_STAT stat:control_resistance +55`. `Immune to 10% enemy attack` (Weaken Enemy Attack) is untouched.
- **Natsu / Nezuko**: 150% reflect (`mechanic:damage_reflection` / `mechanic:reflect_rate`) → `stat:reflect_resistance +150`. Their static ledgers gain that entry in place of the removed immunity record (the affected Python/Rust reference cases, `natsu_aw2_replacement` and `nezuko_nature_targeting`, were regenerated deliberately; the other three cases are byte-identical).
- The original prose of all three is unchanged.

## Assets

Approved batch: 57 files copied verbatim from the reviewed folder, source hash verified against the audit before copying and destination hash after; nothing legacy was used. Mapping (all `CONFIRMED_CANDIDATE`, one AssetId per piece, shared by every stage):

| Category | Source (reviewed folder) | AssetId | Destination under `assets/` |
| --- | --- | --- | --- |
| Equipment (24) | `equipment/<set>-<piece>.jpg` (`yin-yang`, `izanami`, `iron-will`; kunai, shuriken, scroll, armor, headband, cloak, boots, belt) | `asset:equipment:<set_id>:<piece>` (`yin_yang`, `izanami`, `iron_will`) | `images/equipment/<set>-<piece>.jpg` |
| Accessories (24) | `accesories/<set>-<slot>.jpg` (`guren`, `izanami`, `radiance`; headband, necklace, pendant, amulet, bangle, bracelet, gloves, ring) | `asset:accessory:<set>:<slot>` | `images/accessories/<set>-<slot>.jpg` |
| Nezuko (3) | `kamado-nezuko-face.png`, `kamado-nezuko.png`, `nezuko-kamado-skill.gif` | `asset:nezuko:{portrait,stats_card,skill_preview}` | `images/ninjas/nezuko-face.png`, `nezuko.png`, `nezuko-skill.gif` |
| Shodai (3) | `shodai-hokage-face.png`, `shodai-hokage.png`, `shodai-hokage-skill.gif` | `asset:shodai:{…}` | `images/ninjas/shodai-face.png`, `shodai.png`, `shodai-skill.gif` |
| Jigen (3) | `otsutsuki-jigen-face.png`, `otsutsuki-jigen.png`, `otsutsuki-jigen-skill.gif` | `asset:jigen:{…}` | `images/ninjas/jigen-face.png`, `jigen.png`, `jigen-skill.gif` |

Roles: `ITEM_IMAGE` for pieces; `PORTRAIT` (`-face`), `STATS_CARD` (no suffix) and `SKILL_PREVIEW` (`-skill.gif`) for ninjas. The three new GIFs weigh 16.6, 15.9 and 17.4 MB (about 50 MB of the 50.6 MB batch); they load only in the Skill Preview dialog.

**Senju correction:** the eight `senju-<slot>.jpg` files were WebP data. They were renamed to `.webp` with identical bytes, `relative_path` and `media_type` (`image/webp`) fixed, AssetIds and EntityAssetRefs kept.

**Integrity test** (`src-tauri/src/integrity.rs`): file exists; real signature equals `media_type` and extension; `bundle.resources` is an explicit list equal to the registered assets (no glob/folder, sources exist); `entity_id + role` pairs unique and entities valid; SHA-256 of all 68 files pinned; Senju is real WebP with its original ids and no `.jpg` left; the local SHA-256 is verified against published vectors.

## Checks (2026-09-29)

- Rust: **161 tests pass** (`cargo test --workspace --no-fail-fast`; was 128), `cargo fmt --check`, warning-free `cargo clippy --workspace --all-targets -- -D warnings`.
- New coverage: `crates/application/tests/jigen.rs` (23 tests: Jigen attributes, abilities, source text, every effect group, Punch Rate, resistances, immunities, Dispel `PER_ACTIVATION`, Pierce, Incinerate without chance plus DoT basis/timing and the coefficient validation, Superarmor, Upwind/Weakened/Fury, Mahakala, Wind Escape alias, Hashirama & Madara, static evaluation, optional `normal_attack` leaving earlier ninjas unchanged, schema rejections, presentation, Nezuko/Shodai completion, Shodai correction, reflect normalization); `src-tauri/src/integrity.rs` (6); `src-tauri/src/repair.rs` (frozen 0.5.0, 0.5.0 → 0.6.0 with backup and idempotence, modified 0.5.0 preserved, backup failure).
- Frontend: 67 tests, Prettier, TypeScript/Vite build. Python reference cases: 5, 0 failures (through `run_one`).
- **Real desktop (WebView2/IPC/SQLite, debug executable, isolated data dirs): 6 tests pass**, including Nezuko/Shodai/Jigen with real portraits, Jigen's separate Normal Attack card and its GIF preview, and image-backed Equipment/Accessory pages.
- Debug: `target/debug/unlimited-ninja-desktop.exe`. Optimized release rebuilt: `target/release/unlimited-ninja-desktop.exe`.
- **0.5.0 → 0.6.0 simulation on a COPY of the user's database** (the real file, SHA-256 `0F4C285A…`, was 0.5.0 with 10 definitions and 11 assets): the copy opened in the debug build upgraded to 0.6.0 (11 definitions, 68 assets, 68 references, 8/8 Senju `.webp`/`image/webp`), exactly one `catalogue-before-m4-1-*.sqlite` backup was created and its content equals the original 0.5.0 (definitions, assets and references identical), reopening created no second backup, Jigen, Nezuko's data and Senju's eight images rendered. The real database and profile listing were identical before and after.
- **Release in an isolated profile** (`USERPROFILE`, `LOCALAPPDATA` and `APPDATA` redirected under ignored `target/release-iso-0.6.0/`; the real database was never opened): seeded a fresh 0.6.0 catalogue and rendered every review screen without page errors.
- Review screenshots (ignored `target/`): `target/capture-0.6.0-M0HBov/` (debug, 20 screens: Jigen overview/Normal Attack/structured/GIF/Stats Card, Nezuko, Shodai, all six Equipment/Accessory sets, both builders, a library preview), `target/capture-0.6.0-UQ41si/` (same on the release), and the smoke suite `target/desktop-smoke-*/jigen-overview.png`.

## Remaining notes after closure

- Accepted and committed; the next planned milestone is M5D — Semantic Filters for Equipment and Accessories (not started).
- The user's real database upgrades (with a backup) the first time the release or debug app opens it with the real profile.
- `label()` renders the reserved reference as "Hashirama Madara" (accepted); the future ninja will have the ID `ninja:hashirama_madara`.
- The three GIFs add about 50 MB to the repository history.
- A database that is not the shipped 0.5.0 pack keeps the old `senju-*.jpg` paths and would show placeholders for Senju.
