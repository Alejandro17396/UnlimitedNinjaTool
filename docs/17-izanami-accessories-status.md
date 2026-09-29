# Izanami accessories, typed chance scope and pack 0.5.0

Implemented 2026-09-29 on top of the closed M5B; **accepted by the user after visual review on 2026-09-29 and committed** as `caba37d feat(catalogue): add Izanami accessories, typed ChanceScope and pack 0.5.0`. Planned next step: M5C, Manual Accessory Builder (not started). Not a milestone: M5C and the Accessory Builder have not started. Design and decisions: [ADR-022](adr/ADR-022-typed-chance-scope-and-izanami-accessories.md).

## Delivered

- `data/examples/accessories/izanami.json`: `accessory_set:izanami`, BASE plus R1, independent snapshots, literal `source_text`, normalized `display_text`, separate `effects[]`, editorial provenance. R1 piece stats 69500/695000 with the stale-screenshot discrepancy recorded (variant-level and per-bonus editorial notes).
- Domain: `ChanceScope` (typed, optional) on `Effect`; optional `editorial_notes` on `AccessoryVariant`; schema accepts the latter.
- Presentation: Chance shows `· per target` / `· per activation`; the variant read model carries editorial notes and the UI shows an "Editorial notes" block.
- Registry: alias `Damage taken reduction` on `stat:final_damage_reduction`; straight-apostrophe CC Resistance wording added.
- Pack 0.5.0 (ten definitions, eleven assets), frozen `reference-0.4.0.json`, backed-up upgrade from an exact 0.4.0 catalogue; custom catalogues preserved.

## Recorded data

| Bonus | BASE | R1 |
| --- | --- | --- |
| Piece stats | 68000 Force/Chakra/Agility, 680000 Power | 69500, 695000 |
| Force pair | CC Resistance +30%, HP +25%, Bond (20%) | HP +30% |
| Chakra pair | CC Resistance +30%, Strategy/Physical Defense +25%, Strong (20%) | Defenses +30% |
| Agility pair | CC Resistance +30%, Avoid Injury +20%, Position Interchange (self) | Avoid Injury +25% |
| Power pair | CC Resistance +30%, Final Damage Reduction +20%, Weaken Enemy Attack +20% | Final Damage Reduction +25% |
| 8-piece | CC Resistance +5%, Weaken Enemy Attack +5%, Chaotic Storm (20%) on enemy Assaulters | identical, own snapshot |

Bond and Strong: 40%, `PER_TARGET`, all allies including SELF, after the skill, 2 rounds. No chance on Position Interchange or Chaotic Storm.

## Validation

- Rust: new `crates/application/tests/izanami_accessories.rs` (12 tests: BASE/R1 stats, editorial correction, pair/full-set values, no R2, `PER_TARGET`/`PER_ACTIVATION`, no chance on Chaotic Storm, explicit magnitudes over defaults, Final Damage Reduction and aliases, source/display/effects separation, chance-scope validation, presentation, static contributions with events unexecuted) plus three 0.4.0 upgrade tests in `src-tauri/src/repair.rs` (upgrade with backup and idempotence, preservation of modified content/stats/assets, backup failure).
- Frontend: tests for the variant editorial block and the per-target/per-activation Chance cell.
- Real desktop test extended to the new set (variants, R1 stats, editorial note, Chance cells).
- Upgrade dry run on a copy of the real user database: 0.4.0 (9 definitions) to 0.5.0 (10) with backup.

## Pending

Visual acceptance is complete. Dead/removed/inactive ally eligibility is deferred to ScenarioEvaluator. Images for the eight pieces remain placeholders. R2 for this set is not recorded.
