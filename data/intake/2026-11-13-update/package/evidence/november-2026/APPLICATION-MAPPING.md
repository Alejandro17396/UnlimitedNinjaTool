# Proposed application representation

The six intake manifests are analysis records, not schema 0.4 import payloads. They retain
the English source and a proposed mechanical breakdown for later entry. No importer or
runtime code is changed by this batch.

## Ninja identity and media

Candidate IDs should follow the app's current guide (`ninja:custom:<slug>` for user-created
definitions), or the catalogue maintainer's existing source-ID policy for an official pack.
Source thread IDs distinguish the new Hidan-Kakuzu from the July 2016 Hidan & Kakuzu.

| Source | Proposed field |
|---|---|
| Great Jutsu on Hidan-Kakuzu's card | `combat_type: NINJUTSU`, following `tools/intake_pipeline.py` |
| Taijutsu on Sesshomaru's card | `combat_type: TAIJUTSU` |
| Card HP / growth | base attribute `power`; original HP label retained |
| Talent | `talent.name`, complete English `original_text`, declarative effects |
| Beyond Death / Frost Burial | Special Skill, including complete English original text |
| Awakening | `talent_awakenings` operations; no skill awakening invented |
| Portrait / card / GIF | `PORTRAIT`, `STATS_CARD`, `SKILL_PREVIEW` media roles |

Normal/basic attacks remain undocumented. No Fury threshold, normal attack coefficient,
Nature, gender or group membership is invented. Collaboration origin does not change
Sesshomaru's Assaulter role. His additional 100% Physical Attack hit targets the highest-HP
enemy and remains distinct from his 300% all-enemy main hit.

## Effects and targets

Permanent modifiers use `ALWAYS` / `WHILE_SOURCE_ACTIVE` where the source describes
an unconditional passive. `ADD_PERCENT_POINTS` uses 60 for 60%; flat attributes use
`ADD_FLAT`. Card base attributes remain separate from talent percentages.
User clarification HK-01 resolves the grouped Force/Agility/HP +60% phrase as
Force/Agility/Power +60%, also applied to Sesshomaru's equivalent phrase. Hidan-Kakuzu's
separate HP +50% remains HP. The manifests retain raw text and corrected normalized text.

| Intake target | Application target plan |
|---|---|
| SELF | side SELF, selection ALL |
| ALL_ALLIES | side ALLY, selection ALL, include_self true |
| ALL_ENEMIES | side ENEMY, selection ALL |
| ALLY_VANGUARDS | side ALLY, selection ALL, include_self true, role VANGUARD |
| ALLY_SUPPORTERS | side ALLY, selection ALL, include_self true, role SUPPORT |
| ALLY_ASSAULTERS | side ALLY, selection ALL, include_self true, role ASSAULTER |
| RANDOM_ALLIES / RANDOM_ENEMIES | corresponding side, RANDOM, stated quantity; ally include_self true |
| HIGHEST_HP_ENEMY / LOWEST_HP_ENEMY | side ENEMY, HIGHEST / LOWEST, quantity 1, CURRENT_HP ranking |

Ally rules follow `tools/ninja_semantics.py`. Ranked-HP tie behavior remains unspecified.
Enemy Attack reductions remain negative enemy Attack effects. Bearer-local `Weaken enemy
ATK` remains `stat:weaken_enemy_attack`; these are different mechanics. Resistance to attack
reduction uses `stat:attack_reduction_resistance`. Enemy control reductions stay negative
`stat:control_rate`, preserving the engine's derived CC-resistance equivalence.
Percentual control immunity is `stat:control_resistance`, so Sesshomaru AW2's +10% applies
only to allied supporters. No numeric control resistance becomes categorical CC immunity.

## Awakening replacement

Sesshomaru AW1 adds an awakening effect group. AW2 replaces that group, using the current
`ADD_EFFECT_GROUP` / `REPLACE_EFFECT_GROUP` pattern exemplified by Natsu. AW2 removes
AW1's 20% self Ignore Defense, +30% ally Control Rate, +35% ally Final Damage, +25% ally
Punch Rate, -18% enemy Attack and -40% enemy Defense. AW2 retains its own explicitly
stated 10% Attack Reduction Resistance once. His base talent stays active at either stage.

User clarification HK-02 confirms Hidan-Kakuzu cannot perform this S.Block in PvE.
The awakening's 60% S.Block rate and 60% attacker-current-HP loss are therefore PvP-only.
Keep that condition on the S.Block contribution as well as the proc; do not include it in
unconditional PvE totals. The base talent's ordinary 60% Block Rate is separate.

## Configured statuses and events

| Source term | Existing identity | Configuration |
|---|---|---|
| Shatter storm | `status:shatter_storm` | 15%, 2 rounds, self |
| Strong | `status:strong` | 20%, 2 rounds, 2 random allies |
| Chaotic storm | `status:chaotic_storm` | 20%, 2 rounds, 2 random enemies |
| Heal reduction | `status:heal_forbid` | 70% partial reduction, 2 rounds, 2 random enemies |
| Upwind | `status:upwind` | 20%, 2 rounds, 1 random enemy |
| Corrosion | `status:corrosion` | 20%, 2 rounds, 2 random enemies |
| Armor break | `status:armor_break` | 30%, 2 rounds, 2 random enemies |
| Super Defense | `status:super_defense` | 20%, 2 rounds, 2 random allies, 50% proc after being attacked |
| Super Armor | `status:superarmor` | self, 2 rounds, after using a skill |
| Acceleration | `status:acceleration` | 15%, 2 rounds, ally Assaulters, 50% proc after skill, cannot be dispelled |

The prior confirmed intake vocabulary places Heal Reduction in the configured Heal Forbid
family: 70% is its strength, not application chance or a negative Healing Rate modifier.
Other status percentages are magnitudes, separate from proc chances.

Poison wind uses `status:poisonous_wind` for immunity metadata. Other immunity terms
remain categorical and distinct from status grants. Super Dodge/S-Super Dodge immunity
describes bypass of enemy protection, not a grant of that protection to the ninja.

The 30% cleanse/dispel events are after being attacked. Revival is once per battle and
includes its own ally cleanse. Healing, dispels, Fury restoration and additional hits stay
separate actions. A 50% multi-recipient proc does not acquire an invented chance scope.
Declare engine support conservatively in any later application definition.

## Gear and accessories

Each piece gets a stable identity; refinement variants change its stats/bonuses, not its
identity. Stage-specific crops permit selecting the intended artwork. Per-item accessory
attributes are distinct from the 2-piece pair's extra flat attribute. Repeated 8-effect panels
are one full-set bonus. Gear 2/4/6 thresholds are separate groups following current examples;
do not multiply a group by the equipped count or equip alternative weapons simultaneously.

User clarification WA-01 confirms Warlord Force-pair CC Resistance +40% and one
full-set CC Resistance +30%: +70% together. The previous extraction's alleged Power-quadrant
conflict is discarded. Force and Power remain different attributes and different pairs.
Legendary's repeated 8-effect panels also represent a single full-set bonus. Its Force-pair
Damage Rate +40 is confirmed as +40 percentage points (LA-01).

No Warlord statistics are interpolated from costs. WE-03 and the in-game Belt photo confirm
BASE item values of 30000, with 300000 Power for Belt. WE-04 assigns the Discord header
to R5: 71000, with 710000 Power for Belt. Each piece stores explicit BASE/R5 values;
each stage retains its own documented 2/4/6 bonuses. R1–R4 are intentionally omitted at
the user's request. WE-02 confirms Shuriken left, Kunai right, Scroll below.

The user video now establishes Warlord accessory BASE: per-item Force 52000, Chakra 52000,
Agility 54000 and Power 530000. One detailed tooltip per family is visible; the same individual
value is assigned to its partner under the user's explicit instruction. Preserve the new eight
BASE icon crops, distinct from R1/R2. Exact BASE bonuses are in `user-evidence/in-game-reading.json`.
Legendary equipment R1 remains absent.
