# November 2026 source preparation

The six reviewed entries have now been compiled and installed into the habitual application
profile. See `../2026-11-13-update/README.md` and `../2026-11-13-update/deployment.json`.
The manifests here remain source-analysis records, separate from the generated application definitions.

This is an isolated English intake batch for review. It contains six candidate entries,
11 unmodified Discord attachment files, the user-supplied video and Belt photo, two English
kit transcriptions, and 66 individual lossless crops with native pixel coordinates and
SHA-256 provenance (eight BASE accessory crops are from decoded video frames). Application
definitions and registered media are generated in the separate update package.

| Entry | Documented content | Folder |
|---|---|---|
| Hidan-Kakuzu | October 2026; Vanguard; talent, AW1, Special Skill, card, portrait, animated GIF | `ninjas/Vanguard/Hidan-Kakuzu/` |
| Sesshomaru | November 2026; Assaulter; talent, AW1/AW2, Special Skill, card, portrait, animated GIF | `ninjas/Assaulter/Sesshomaru/` |
| Legendary equipment | BASE and R2; eight item identities; 2/4/6 bonuses | `equipment/legendary/` |
| Legendary accessories | BASE and R1; eight slots; four pair bonuses and one full-set bonus | `accessories/legendary/` |
| Warlord equipment | BASE 30000 / Belt 300000; R5 71000 / Belt 710000; separate BASE/SSR5 bonuses | `equipment/warlord/` |
| Warlord accessories | BASE from game video plus historical R1/R2; eight slots; pair/full-set bonuses | `accessories/warlord/` |

Open `asset-review.png` for the labelled crop contact sheet. Read each folder's
`manifest.json` for the source wording, values, targets, triggers, durations and proposed
stat mapping. The six clarification questions have been resolved in `user-clarifications.json`;
`review-queue.json` records their closure. The later explicit user instruction authorized
application entry; the deployment summary records the completed installation.
`sources.json` identifies every original attachment and source message. Expiring Discord
query strings are deliberately omitted from stable attachment references.

## Conventions retained

- Ninja portrait, stats card and animated skill preview are separate roles. The original
  GIFs are copied byte for byte and retain their animation.
- Accessory order: Headband, Necklace (Force); Pendant, Amulet (Chakra); Bangle, Bracelet
  (Agility); Gloves, Ring (Power). Source header attributes apply per individual item,
  following the previously confirmed intake convention.
- Equipment has Kunai, Shuriken, Scroll, Headband, Armor, Cloak, Boots and Belt identities.
  Three weapon alternatives occupy one weapon slot; a build has six simultaneous slots.
  Assign artwork by the picture: Legendary's armor appears before its headband.
- Piece images retain their frames, colors and native dimensions. No repainting, image
  generation, background removal or resampling. Stage images are retained separately.
- Missing stages remain absent: no Legendary equipment R1,
  future Warlord equipment R6 or accessory R3 values are invented. Warlord equipment R1–R4
  are intentionally omitted at the user's request; only BASE and R5 are prepared. Warlord accessory BASE
  is now documented by the user's video.
- Warlord's equipment image includes **Warlord Base** and **SSR5 Warlord** bonus blocks.
  The user confirms the Discord header belongs to R5: 71000 per non-Belt piece, 710000
  Power for Belt. BASE values are 30000 per non-Belt piece and 300000 Power for Belt,
  supported by the Belt photo and direct clarification. Both stages have documented 2/4/6
  bonuses; no R5 evidence gap remains. Shared artwork stays under `SOURCE`.
  Weapon artwork is confirmed: Shuriken left, Kunai right, Scroll below.
- Warlord costs are excluded. Repeated 8-effect blocks are one full-set bonus, not four
  additive copies. The Force pair gives CC Resistance +40%; the full set adds +30% once,
  giving +70% combined. The previous claimed Power-quadrant discrepancy was an extraction
  error, now superseded by the user's clarification. Legendary uses the same one-full-set
  structure; its Force-pair Damage Rate +40 is confirmed as +40 percentage points.
- Current Warlord BASE accessory attributes per item: Force 52000, Chakra 52000,
  Agility 54000, Power 530000. One tooltip per family is shown; the user explicitly confirms
  equal stats for its partner. The eight current BASE icons are cropped from named in-game
  list rows, preserving their colors without reusing R1/R2 artwork.
- Percentage magnitudes, proc chances and flat values are separate. Conditional procs
  remain conditional. The `static_stat_plan` is an analysis proposal, not a validated
  application definition or a claim that combat mechanics execute in the engine.
- `ALL_ALLIES` and role-filtered ally labels are intake descriptors. The existing ninja
  parser maps these to ALLY with `include_self: true`, preserving any role restriction.
  See `APPLICATION-MAPPING.md` for the explicit target and status mapping.
- The fourth ninja base attribute is labelled HP in the game card; the application stores
  that base attribute as Power. Its original label remains documented.
- The grouped Force/Agility/HP +60% talent phrase means Force/Agility/Power +60%, as the
  user clarified. Hidan-Kakuzu's separate self HP bonus remains +50%; Sesshomaru's all-allies
  HP +40% remains separate. Raw English text is retained alongside corrected normalized text.
- Hidan-Kakuzu AW1's S.Block and its attacker-current-HP reduction do not function in PvE.
  The ordinary Block Rate in his base talent is a separate effect.
- Sesshomaru AW2 replaces AW1 completely. It must not accumulate AW1's removed effects.
- Missing Normal Skill text remains unknown. The documented named skills are Special
  Skills, following the existing ninja intake convention.

## Review before application entry

1. Review the recorded decisions in `user-clarifications.json`; original evidence stays intact.
2. Turn the intake proposals into schema 0.4 application definitions using the current
   registry/vocabulary. This batch deliberately uses its own review format and must not be
   fed directly to Import JSON.
3. The reviewed definitions and media have been installed through the conservative package API,
   following the later explicit user instruction. Further changes remain separate updates.

References inspected read-only: `docs/catalogue-ai-guide/README.md`,
`docs/10-assets-and-persistence.md`, `data/reference/accessory_slots.json`, current examples,
and the prior `UnlimitedNinjaIntake` classification rules, crop provenance and ninja manifests.
No external intake files were edited.

## Later in-game evidence

See `user-evidence/IN-GAME-REVIEW.md` for the current BASE statistics and pair/full-set
bonuses. `user-evidence/video-manifest.json` records the original MP4 hash and 51 decoded
native-size frames. `user-evidence/in-game-reading.json` links the four detailed tooltips to
their sampled frames and records the direct-vs-paired-stat evidence. Costs, sale prices,
unrelated UI and audio are excluded from the gameplay data.

## Reproduction and checks

`python prepare.py` copies only the 11 named downloaded originals and rewrites this batch's
JSON. `pwsh -File crop-assets.ps1` creates the crops, compares every saved pixel to
the corresponding native source rectangle, records file hashes and verifies GIF frame counts.
`python verify.py` checks paths, hashes, crop counts, JSON and proposed stat references.
Scripts operate only inside this batch directory, apart from reading those named Downloads.
`extract-video.py` additionally archives the two explicitly supplied source files and uses
a temporary FFmpeg wheel to decode the video; it requires the bundled Pillow-enabled Python.
