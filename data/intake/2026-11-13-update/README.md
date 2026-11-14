# Installed November 2026 catalogue update

Package: `unlimited-ninja-intake` / `2026.11.13-november-additions`.
Installed successfully in the user's habitual Windows application profile on 2026-11-13.
The previous 185 definitions remain unchanged; the catalogue now contains 191 definitions:
83 Ninjas, 57 Equipment sets and 51 Accessory sets. All six new definitions are in English.

| Definition | Identity | Available stages |
|---|---|---|
| Hidan-Kakuzu | `ninja:source_1560725954488172585` | BASE, AW1 |
| Sesshomaru | `ninja:source_1570387175424528445` | BASE, AW1, AW2 (replaces AW1) |
| Legendary Equipment | `equipment_set:legendary` | BASE, R2 |
| Warlord Equipment | `equipment_set:warlord` | BASE, R5 |
| Legendary Accessories | `accessory_set:legendary` | BASE, R1 |
| Warlord Accessories | `accessory_set:warlord` | BASE, R1, R2 |

Warlord Equipment R1–R4 are intentionally absent. BASE item stats are 30000 / Belt Power
300000; R5 item stats are 71000 / Belt Power 710000. Each has its own 2/4/6 bonus blocks.
Warlord accessory per-piece BASE attributes are Force 52000, Chakra 52000, Agility 54000
and Power 530000. Pair bonuses and the single full-set bonus remain separate; complete-set
CC Resistance is 70 percentage points at all three recorded stages.

## Media and source preservation

38 new primary media registrations: two portraits, two full stats cards, two original animated
GIFs and 32 item icons. Following the existing application contract, a stable piece has one
representative ITEM_IMAGE shared by its stages. The current BASE in-game Warlord accessory
crops are the registered representative images. All reviewed R1/R2 artwork and provenance
remain separately archived in preparation and the package's evidence directory.

The original English wording and user-confirmed corrections remain separate. The grouped
Force/Agility/HP +60% wording is represented as Force/Agility/Power +60%. Hidan-Kakuzu's
HP +50% is separate; AW1 S.Block carries its confirmed PvP condition. Dynamic combat actions
remain declarative; revival and attacker-current-HP loss are retained as source mechanics,
without introducing a new combat simulator.

## Installation and verification

- The official conservative `plan-package` / `apply-package` API was used, with its automatic
  consistent backup. No whole-catalogue replacement CLI was used.
- Plan: exactly six new definitions, 38 assets and 38 links; zero conflicts and zero updates
  to existing entries.
- Installed first into an isolated copy of the real profile. Real desktop IPC checks verified
  all stage lists, native image/GIF loading, Sesshomaru AW2 replacement, all nine set-stage
  builds, numeric bonuses and the one-time full-set contribution.
- Installed the same package into the habitual profile. All 185 prior definitions were checked
  for equality. `user-data.sqlite` retains the same SHA-256 before and after installation.
- A repeated installation was a byte-identical no-op. Catalogue revision advanced from 10 to 11.

Local detailed evidence (under ignored `target/november-2026-validation/`):
`install-report.json`, `desktop-smoke-report.json`, `sesshomaru-awakenings.json`,
`desktop.png`, and `live-install-report.json`. `deployment.json` retains a compact summary.

## Rebuild

`python tools/build_november_catalogue_update.py` reads the reviewed preparation and the
previous package to generate this cumulative package. Prior definitions and media are copied
unchanged. Package media are generated and excluded from Git.

Use `tools/install_november_catalogue_update.py` for the task-specific plan/apply checks;
it defaults to a read-only plan and requires `--apply` to install. Never use the initial-import
six-batch driver for this update. `tools/november-catalogue-smoke.mjs` verifies a real desktop
instance against an explicitly isolated profile.
