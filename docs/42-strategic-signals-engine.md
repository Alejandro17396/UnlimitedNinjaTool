# 42 — Strategic Signals Engine (Strategic Profiles v1)

2026-10-07 supplement: [docs/44](44-strategic-impact-projection.md) / [ADR-046](adr/ADR-046-strategic-impact-projection.md)
add an unbanded receiver/context projection in parallel. The scoring rules documented here remain
the production rules; Phase A does not replace them or change thresholds.

Date: 2026-10-06. Status: **accepted after the user's review and committed** (see CURRENT-STATE). Decision
record: [ADR-044](adr/ADR-044-strategic-signals-engine.md). Specification/handoff it implements:
`C:\IA\STRATEGIC-PROFILES-ANALYSIS.md` (regenerated on catalogue revision 9; kept unchanged, it
stays the reference for the evidence behind every rule below).

This milestone is the **domain/application layer only**: no Guided Discovery UI, no Library
chips, no filters, no help pages, no Tauri command, no frontend, no persistence change, no
catalogue change.

## 1. What it does

It derives four strategic profiles for every Ninja, Equipment set and Accessory set from the
structured catalogue alone:

| Profile | v1 meaning |
|---|---|
| `TANKING` | mitigation and survivability |
| `DAMAGE` | damage amplification |
| `CONTROL` | **CC Support / Enablement only**: Control Rate, enemy CC Resistance reductions |
| `ANTI_CONTROL` | CC Resistance and its defensive equivalent (enemy Control Rate reduction) |

There is **no stored membership** (`Tank = [...]` does not exist anywhere). Profiles are
recomputed from `SignalAtom`s against catalogue-relative populations whenever the catalogue
changes; a new Ninja changes populations, percentiles and possibly bands of others by itself.
Every result keeps the atoms, populations and statistics behind it, so a future "Why?" button
needs no new logic.

## 2. Architecture

```
engine::strategic (pure, deterministic; crates/engine/src/strategic/)
  model.rs      SignalAtom and its vocabulary (unit, signal, recipients/scope, availability…)
  classify.rs   stat / mechanic / status → family, axis, role, direction, channels
  extract.rs    entity + stage → atoms + not-evaluated text
  normalize.rs  population statistics → band (ECDF mid-rank, shrinkage, ratio guard, templates,
                rare capabilities); bands and thresholds
  profile.rs    contributions → axes → profiles; StrategicIndex; counters + coverage; channels;
                hybrids; requests (tier, lens, units)
  query.rs      multi-profile AND queries
application::strategic_profiles (crates/application/src/strategic_profiles.rs)
  read-only use cases over a CatalogueSnapshot (active catalogue only)
```

Reused, never re-implemented:

| Concern | Reused API |
|---|---|
| Awakenings (ADD / REPLACE / REMOVE, stages never summed) | `engine::resolve_ninja`, `available_awakening_stages` |
| Static vs conditional | `engine::static_blocker` (+ the `QUANTITY_SELECTION` rule of `apply_effect_with`) |
| Whether a Ninja receives its own qualified buff (carrier lens) | `engine::target_candidates` with `ninja_build::ninja_actor`, for every Nature the build can assign |
| Equipment 2/4/6 cumulative bonuses per stage | crate-root `choose_bonus` + `equipment_build::available_stages` |
| Accessory pair / 8-piece bonus per stage | `accessory_build::{select_pair_bonus, select_full_bonus, accessory_progression}` |
| Supported stat metadata (DoT types) | `defensive::supported_stat_metadata` |
| Stat aliases | `domain::canonical_stat_id` |

A test pins that the scope classification agrees with `ninja_filter::static_target_scopes` on every
plain target of the real catalogue.

## 3. `SignalAtom`

One atom = one catalogue action × one recipient selector, read strategically:

| Field | Content |
|---|---|
| `entity_kind`, `entity_id` | Ninja / Equipment / Accessory and its ID |
| `unit` | `Ninja{ability}` (Talent, TalentAwakening{stage, group}, NormalAttack, Skill), `EquipmentSet{pieces, bonus_threshold, bonus_stage}`, `AccessoryPair{family, slots, bonus_stage}`, `AccessoryFullSet{bonus_stage}` |
| `stage` | stage the entity was resolved at |
| `signal` | `Stat{stat_id, operation, cap_policy, metadata}`, `Immunity`, `Status`, `StatusStat` (a stat a status carries), `Damage{type, basis}`, `Heal`, `Cleanse`, `Dispel`, `RestoreFury`, `LoseHp` |
| `family`, `axis`, `role`, `direction` | classification (§4); `Penalty` = a cost to that axis |
| `value`, `magnitude` | recorded signed value; strategic size (absolute) |
| `recipients` | the **complete `TargetSelector`** as recorded, its `ScopeKey` (class + qualifier kinds) and lenses |
| `availability` | level + trigger, `static_blocker` reason, chance (+ scope), lifetime, timing, conditions, calculation support |
| `channels` | Direct / DoT / Pierce evidence of the axis |
| `unscored_reason` | why a numeric atom is never scored (multiplier, unsupported stacking/metadata, no calculation support, categorical) |
| `provenance` | effect ID, action index, `source_text`, `via_status` |

## 4. Profiles, axes and roles

Roles: **Core** (scored into the profile), **Counter** (situational; scored and explained apart,
never in the profile level), **Capability** (listed, never scored in v1), **Secondary** (Tempo:
normalized for detail, no profile), **Utility** (out of every profile).

| Profile | Core axes | Counters | Capabilities |
|---|---|---|---|
| Tanking | Enemy ATK ↓, Weaken Enemy Attack, DEF, AIR, Enemy DR ↓, FDR, Enemy FD ↓, FD Received ↓, Crit defense, Special defense (block/dodge/s.block…), Defense Shield, Enemy DoT ↓, HP (+Power), Healing rate, Aid | Resist Ignore Defense, Penetration resistance, Reflect resistance, debuff immunities | Protection statuses (Super Dodge, Superarmor…), Heal |
| Damage | ATK, Enemy DEF ↓, Ignore Defense, DR, Enemy AIR ↓, FD, Enemy FDR ↓, Enemy FD Received ↑, Crit, Special hit, Penetration damage, DoT damage | Attack reduction resistance, Defense Shield resistance, Super Dodge bypass, enemy healing ↓, enemy Aid ↓ | Direct / Penetration hits, DoT application, Dispel |
| Control | CC Rate, Enemy CC Resistance ↓ (incl. seal/disable resistance ↓) | — | Structured CC application |
| Anti-Control | CC Resistance, Enemy CC Rate ↓ | Specific CC resistance (seal, disable), CC immunities | CC-free grant, Cleanse |
| Tempo (secondary) | Speed/Agility, Enemy Speed ↓, Punch, Enemy Punch ↓, Fury, fury-reduction immunity | | |
| Utility | Force/Chakra attribute, negative utility (Painful Will, Heal Forbid, Weakened State's prevention…), other status applications, costs | | |

The tables in `classify.rs` map **vocabulary** (stat ID × recipient side × sign), never entities.
Categorical immunities are classified from the catalogue: immunity to a status with a `PROTECTION`
mechanic is an offensive bypass, to a status classified `CC` is a CC immunity; the only listed
vocabulary is `NON_STATUS_CC_STATES` (chaos, disable, petrification, … — CC states recorded as
mechanics but not as statuses) and `TEMPO_IMMUNITIES` (fury reduction). An applied status yields
its own atom plus one `StatusStat` atom per stat it carries (at the explicit or default magnitude;
no operation is claimed), so Armor Break is an event `Enemy DEF ↓` and Weakened State's prevention
is a utility, never Control.

## 5. Availability and tiers

| Level | Rule |
|---|---|
| `STATIC` | `ALWAYS`, no `static_blocker`, no limited quantity, unqualified recipients |
| `FORMATION` | as STATIC but recipients qualified (role, nature, gender, combat type, character, group, main character — of either side) |
| `CONDITIONAL` | `ALWAYS` but blocked: chance, condition, ranking / random / limited selection, timing, lifetime, unsupported extension, no calculation support |
| `EVENT` | any other trigger (skills, normal attack, on attacked…) |
| `TEXT_ONLY` | only in text: reported as `NotEvaluated`, never an atom |

A request reads a **tier**: `GUARANTEED` (STATIC), `BASE` (STATIC + FORMATION, the default; each
contribution keeps its level so the formation dependency is visible) or `POTENTIAL` (adds
CONDITIONAL and EVENT at nominal magnitude, with chance, duration and trigger kept). A conditional
or event signal is never turned into a guaranteed one: it has its own population and is never
added to a static value.

## 6. Scopes, populations and lenses

Scope classes: `SELF`, `TEAM`, `TEAM_EXCEPT_SELF`, `TEAM_QUALIFIED`, `ALLY_SELECTED`,
`ENEMY_TEAM`, `ENEMY_QUALIFIED`, `ENEMY_SELECTED`. The exact selector (roles, natures, genders,
group, main character, selection, quantity, ranking key) always stays on the atom.

A **population** (`PopulationKey`) is: entity kind × unit class (`NINJA_TALENT`, `NINJA_ABILITY`,
`EQUIPMENT_SET_2/4/6`, `ACCESSORY_PAIR`, `ACCESSORY_FULL_SET`) × axis × stat family (Physical /
Strategy twins share one) × operation × scope class (+ qualification: `CATEGORY` for
role/nature/gender/combat type, `IDENTITY` for character/group/main character, `EXTENSION`) ×
availability level. `+50 AIR SELF` and `+50 AIR TEAM` are different populations; a Ninja team aura
is never compared with a 6-piece bonus.

Nothing is divided by team size. `ALLY_SELECTED` keeps its own population and its selector: Orochimaru
(Akatsuki)'s "+50 Avoid Injury to the lowest-HP ally" is one atom of 50 with
`LOWEST × 1 CURRENT_HP`, CONDITIONAL (ranking), never 10 to the team.

**Lenses** (`Carrier`, `Enabler`, `Suppressor`) are a request filter: Carrier = what the unit
itself receives (self; allies-including-self when the engine's selector rule says the Ninja is a
recipient for some Nature; for gear: self or allies-including-self), Enabler = given to allies,
Suppressor = applied to enemies.

## 7. Contributions

Per entity and population: atoms with the **same exact signal, recipients and unit instance**
(static ones) add up (talent aura + awakening aura to the same allies); everything else is an
**alternative** and the strongest is the value: Physical/Strategy twins, disjoint recipients
(Vanguard 20 / Assaulter 35 / Support 30 → 35, never 85), two Accessory pairs, two skills, and any
two conditional/event effects (so exclusive branches are a maximum). All variants are kept.
Equipment units are cumulative: the 6-piece unit holds the 2-, 4- and 6-piece bonuses.

### 7.1 Effective carrier totals (what the unit itself receives)

Populations stay per scope, but the Carrier lens also answers "what does the unit really
receive?". `EntityProfile.carrier` (`CarrierSummary`, module `carrier.rs`) is **derived after
extraction and normalization**: it adds, per exact stat + operation + cap policy (the grouping of
`summarize_entries`), the stat atoms that reach the unit **at the same time**:

* availability STATIC, or FORMATION when the unit itself qualifies (tier `GUARANTEED` reads STATIC
  only); conditional and event signals are never added (in tier `POTENTIAL` they are listed as
  `NOT_SIMULTANEOUS`);
* one coexistence context: a Ninja's talent + awakening groups in force at its stage; an Equipment
  set's largest cumulative unit (`EQUIPMENT_SET_6`; 2 and 4 pieces are subsets); an Accessory
  set's four pairs + 8-piece bonus (`ACCESSORY_8_PIECES`);
* recipients through the engine's selector rule: each atom records its `CarrierReach` (`ALWAYS`,
  `NATURES[...]`, `NO`, `DEPENDS_ON_WEARER`) from `target_candidates` for every Nature the build can
  assign. A total reports `guaranteed` (whatever the Nature), `best` and `best_natures`;
  `with_nature(n)` gives any build. Buffs for different Natures are never added together;
  qualified gear buffs are listed as `DEPENDS_ON_WEARER`, multipliers / unsupported stacking as
  `NOT_ADDITIVE`; costs (negative values) are part of the total.

Each part keeps its atom, scope, availability and a `ContributionRef` (its population, band, and
whether it is the chosen variant). Example — Hashirama-Madara at AW1: Physical (and Strategy)
Defense **+115 = +80 SELF + 35 TEAM**; Avoid Injury **70, or 110 with a Fire/Water/Earth build**
(+40 to those allies). Totals carry **no band**: banding them would need a separate population of
totals (mixing template self stats with team auras), a decision for later; the SELF / TEAM
populations are untouched (DEF SELF stays 80). A test proves the totals equal the engine's own
`evaluate_static` ledger for the Ninja itself for all 81 Ninjas × 6 Natures (enemy-targeted
defensive equivalences excluded: they are the Anti-Control axis "Enemy CC Rate reduction").

## 8. Normalization

For a value `v` in its population (`n` contributors, `universe` = entities of the kind with that
unit):

1. **Rare capability**: `n ≤ rare_max_contributors` (3) → no percentile, `RARE_CAPABILITY`
   (shown apart, never in the profile level).
2. **Template**: if one value is held by ≥ `template_mode_share` (60 %) of the universe → `MODE`
   baseline; else if ≥ `universal_prevalence` (80 %) of the universe contribute → `MEDIAN`
   baseline. Only the excess `v − baseline` is ranked (among the excesses); at or below the
   baseline → band `—` (`AT_OR_BELOW_TEMPLATE`, with the raw percentile still reported).
3. **Mid-rank ECDF** `q = (#below + ½ #ties) / n`, shrunk `q' = (n·q + n0·½)/(n + n0)`, `n0 = 3`.
4. **Magnitude guard** `ratio = v / median(population)` (recorded values).
5. Band = `min(band(q'), band(ratio))`; a Tukey upper outlier (`> Q3 + 1.5·IQR`, `IQR > 0`) whose
   `band(q')` is Exceptional stays Exceptional.
6. **The median value is never High** (user decision, §10.2): the ratio band reaches High only
   with `ratio > 1.0`; a value equal to its population's median is at most Moderate, whatever its
   ties make its percentile.

Small populations cannot reach Exceptional by rank alone (the top of 8 has `q' ≈ 0.82`); this is
the intended contraction. Everything is in `NormalizationConfig` (`shrinkage_n0`,
`template_mode_share`, `universal_prevalence`, `rare_max_contributors`, `tukey_k`,
`outlier_unlocks_exceptional`, `bands`).

## 9. Bands

`NONE (—) < MINOR < MODERATE < HIGH < VERY_HIGH < EXCEPTIONAL`. Default thresholds
(`BandThresholds`, lower bounds of Moderate / High / Very High / Exceptional): percentile
`0.35 / 0.60 / 0.80 / 0.93`, ratio `0.75 / 1.0 / 1.25 / 1.6`, all inclusive except the ratio's High
bound, which is strict (`ratio > 1.0`). Each contribution keeps `n`,
universe, median, raw and shrunk percentile, ratio, both partial bands, template and outlier flag.

## 10. From axes to a profile

* Axis band = its best scored contribution (tie-break: shrunk percentile).
* Profile band = **peak axis**; breadth lifts it **one band at most**, only when at least
  `breadth_min_axes` (4) core axes reach `breadth_min_band` (High).
* Shape (derived, never stored): **Specialist** (peak ≥ Very High and second ≤ Moderate),
  **Generalist** (≥ 3 axes High+), **Dual** (2 axes High+), **Peak** (otherwise).
* "A = FDR +45 vs B = DEF/AIR/FDR +20" holds: a synthetic test shows A Very High (specialist)
  above B, and that three weak stats are three weak stats.
* **Hybrid** (derived label): two or more profiles at `StrategicConfig::hybrid_min_band`
  (`DEFAULT_HYBRID_MIN_BAND` = **HIGH**) or more, e.g. "Tanking / Damage hybrid".

All of these live in `StrategicConfig`.

### 10.1 Two different thresholds (do not confuse)

| Concept | Where | Default | Meaning |
|---|---|---|---|
| Multi-profile **query filter** | `ProfileQuery::min_band` | `DEFAULT_QUERY_MIN_BAND` = **MODERATE** (caller may ask HIGH) | AND: every selected profile must reach it |
| **Hybrid label** | `StrategicConfig::hybrid_min_band` | `DEFAULT_HYBRID_MIN_BAND` = **HIGH** | descriptive label when ≥ 2 profiles reach it |

They are independent: a Ninja with Tanking Moderate + Damage Moderate matches the default
`TANKING + DAMAGE` query and is not a hybrid (pinned by a test). Neither default changed.

### 10.2 Hybrid sanity check and the median decision (revision 9, MAX, tier BASE)

The first sanity check found **36 High+ axes whose value was exactly the median of their population**
(Ninja CC Rate +30 to nature allies 16, team FD 30 9, team CC Resistance 25 5, team Ignore Defense
40 4, Equipment 4-piece CC Rate 2): in tie-heavy distributions with a lower tail, the mid-rank of the
modal value exceeds 0.60, and the ratio guard allowed High from ratio 1.0. With 10+ core axes per
profile this made the *typical* value of a population carry profiles to High (71 hybrids: Ninja
39 / 81, Equipment 17 / 55, Accessory 15 / 49).

**Decision (user, 2026-10-06): the median value is never High.** `BandThresholds::by_ratio` keeps
every bound inclusive except High's, which must be exceeded: High needs `ratio > 1.0`; `ratio == 1.0`
is at most Moderate. Percentile thresholds, ECDF, shrinkage, templates, the other ratio bounds and
`DEFAULT_HYBRID_MIN_BAND` (High) are unchanged. Now no High+ axis sits at its population median.

Result: 33 profile bands moved High → Moderate (none in any other direction): 31 Ninja profiles
(Control 16, Damage 10, Anti-Control 5) and 2 Equipment Control profiles (Amegakure, Heroism), each
whose peak was a median-valued contribution. Ninja High+ per profile: Tanking 46 (unchanged),
Damage 36 (was 46), Control 3 (was 19), Anti-Control 4 (was 9).

Hybrids now: **Ninja 20 / 81, Equipment 15 / 55, Accessory 15 / 49** (50 / 185; was 71).

| Combination | Ninja | Equipment | Accessory |
|---|---|---|---|
| Tanking / Damage | 15 | 8 | 7 |
| Tanking / Anti-Control | 1 | 2 | 5 |
| Tanking / Control | — | 3 | — |
| Damage / Control | 1 | — | 1 |
| Damage / Anti-Control | 1 | — | — |
| Tanking / Damage / Control | 1 | — | — |
| Tanking / Damage / Anti-Control | 1 | 2 | 1 |
| Tanking / Damage / Control / Anti-Control | — | — | 1 |

Equipment/Accessory hybrids are mostly genuine (sets with strong AIR/HP and strong DR/ATK bonuses);
19 Ninja Tanking peaks are still team HP 40 (ratio 1.14, above the median 35, so High remains).
Information-only what-if in `strategic_report`: hybrid label at Very High → 2 / 4 / 1 (not adopted).

## 11. Damage channels

Each Tanking/Damage axis carries Direct / DoT / Pierce evidence (`APPLIES`, `DOES_NOT_APPLY`,
`UNKNOWN`). A profile reports, per channel, the best band of the axes that act on it and the axes
whose effect there is an open question (`unverified_axes`, never counted). Examples: enemy ATK
reduction acts on all three; DEF/AIR/FDR on Direct only; Penetration resistance on Pierce only;
Weaken Enemy Attack Direct + unknown on DoT/Pierce (open Q14); Defense Shields unknown everywhere
(open Q1, Q2, Q6). HP, healing and Aid are survivability, not channel mitigation. This allows
"Tanking Very High — strong vs Direct, nothing known vs Pierce" without claiming more.

## 12. Counters and coverage

Counters are normalized in their own populations and reported apart. Coverage is computed only
where the arithmetic is confirmed point for point:

| Counter | Against | Rule |
|---|---|---|
| Resist Ignore Defense | every Ignore Defense population | neutralized when RID ≥ ID (Excel H6; excess lost) |
| Defense Shield resistance | every Defense Shield population | subtracts points from the coefficient (`mechanic:defense_shield_resistance`) |

Each entry: population, `n`, sources neutralized, fraction, maximum source (single source, no
stacking). Penetration resistance, Reflect resistance, Attack reduction resistance and categorical
immunities get **no** coverage (formula disputed or unknown).

## 13. Stages, Equipment and Accessories

Discovery (`DiscoveryStage::Max`) evaluates every Ninja at its highest awakening and every set at
its highest recorded stage; `DiscoveryStage::Base` exists. Any other stage of one entity is
evaluated on request (`ninja_signals` / `equipment_signals` / `accessory_signals` +
`StrategicIndex::evaluate`, or `application::strategic_profile_at`) against the discovery
populations — ready for a future `Base | Current | Max` switch. Equipment units: 2-, 4-, 6-piece
cumulative per stage; Accessories: each canonical pair and the 8-piece bonus per stage. Flat piece
stats are not part of the profile (v1, as the analysis proposed).

## 14. Text that is not evaluated

`NotEvaluated` records (availability `TEXT_ONLY`): talent/awakening lines no effect names as its
`source_text` (`UNCOVERED_SOURCE_TEXT`; the title line is skipped; awakenings whose groups were all
replaced/removed are skipped), containers whose effects name no line (`COVERAGE_UNVERIFIED`),
skills / normal attacks without effects (`SKILL_TEXT_ONLY`), editorial notes
(`EDITORIAL_NOTE`, including gear "Pending combat mechanics"), pending skill awakenings. Rev 9 at
MAX: Ninjas 92 uncovered lines, 10 unverified containers, 67 text-only skills, 5 notes; Equipment
82 and Accessories 122 editorial notes. Nothing is parsed into effects.

## 15. Public API

Engine (`engine::strategic`):

```rust
// extraction
ninja_signals(&NinjaDefinition, &Stage, &StatCatalogue) -> Result<EntitySignals>
equipment_signals(&EquipmentSetDefinition, &Stage, &StatCatalogue) -> Result<EntitySignals>
accessory_signals(&AccessorySetDefinition, &Stage, &StatCatalogue) -> Result<EntitySignals>
ninja_stages / equipment_stages / accessory_stages, scope_key, classify_stat, classify_immunity,
classify_status, stat_family, contributions(atoms)
// index
StrategicIndex::build(&StrategicCatalogue, DiscoveryStage, StrategicConfig) -> StrategicIndex
StrategicIndex::{from_signals, entities, signals, skipped, populations, population, config}
StrategicIndex::profile(&ContentId, &ProfileRequest) -> Result<EntityProfile>
StrategicIndex::profiles(&ProfileRequest) -> Vec<EntityProfile>
StrategicIndex::evaluate(&EntitySignals, &ProfileRequest) -> EntityProfile   // any stage
StrategicIndex::query(&ProfileQuery) -> Result<Vec<QueryMatch>>
match_profile(&EntityProfile, &ProfileQuery), rank_matches(&mut [QueryMatch])
DEFAULT_QUERY_MIN_BAND (MODERATE, query filter), DEFAULT_HYBRID_MIN_BAND (HIGH, hybrid label)
// carrier totals (EntityProfile.carrier)
CarrierSummary { context, totals: Vec<CarrierTotal>, not_added }, CarrierTotal::with_nature
// normalization
PopulationStats::new, normalize, mid_rank, shrink, quantile, Band, BandThresholds,
NormalizationConfig
```

`ProfileRequest { tier, lens, units }`; `ProfileQuery { profiles, min_band (default MODERATE),
request, kinds }` — AND semantics, ordered by bottleneck band, then band sum, then peak, then
name/ID. `EntityProfile` = four `ProfileResult`s (band, peak axis/band, breadth lift, strong axes,
shape, ranked axes with every `ScoredContribution`, rare capabilities, counters with coverage,
categorical counters, capabilities, penalties, unscored atoms, channels) + hybrid, Tempo
contributions, utilities, unclassified atoms, effective carrier totals (§7.1), not-evaluated text
and how many atoms the request left out. Everything is `Serialize`; requests/queries/config are also `Deserialize`.

Application (`application::strategic_profiles`): `strategic_index(snapshot, stage, config)`,
`strategic_profile(snapshot, id, request)`, `strategic_profile_at(snapshot, id, stage, request)`,
`strategic_query(snapshot, query)` — over the active catalogue (archived content is not
discovered), read-only.

Manual review tool (no UI yet): `cargo test -p engine --test strategic_report -- --ignored
--nocapture` prints every entity's four profiles; `SP_FILTER="Name;Other"` adds the full "Why?"
detail, `SP_TIER=GUARANTEED|BASE|POTENTIAL`.

## 16. Real examples (revision 9, MAX, tier BASE)

| Ninja | Tanking | Damage | Control | Anti-Control | Notes |
|---|---|---|---|---|---|
| Hashirama-Madara (AW1) | Very High (specialist DEF: self +80, catalogue max, ratio 2.7) | Very High (specialist DR: team +40) | — | Moderate | P/S shields 60 to role-qualified allies = rare capability (60, never 120); carrier: DEF +115 (80 SELF + 35 TEAM), AIR 70 / 110 with a Fire-Water-Earth build; "Every 10% self hp loss…" reported not evaluated; Tanking/Damage hybrid |
| Orochimaru (Akatsuki) (AW1) | Very High (generalist: enemy ATK −35, team HP 40, team FDR 40, team DEF 50 → peak High + breadth) | High (team ATK 35) | — | — | +50 AIR to the lowest-HP ally: CONDITIONAL, ALLY_SELECTED, rare capability in POTENTIAL only; enemy CC Rate −25 rare |
| Kurotsuchi (AW1) | High (team AIR 40) | — | — | — | team DEF 40 (twins, not 80), team HP 30; RID 40 counter neutralizes 8/9 team-ID sources |
| Human Path Pain (AW1) | High (team HP 40) | Moderate (peak team Ignore Defense 40 = the population median, AW1) | Moderate | Moderate | BASE has no Ignore Defense |
| Armored Jiraiya (AW1) | — | Very High (specialist FD: team +40, outlier) | High (enemy CC Res −30 to women, FORMATION) | Minor | Reflect Res 170 is a **counter** (template 150, Moderate), never Tanking |
| Ōtsutsuki Jigen (AW1) | Very High (specialist HP: team +45; ratio 1.29 holds it below Exceptional) | High (peak own DR 80; team FD 30 is the median → Moderate) | — | Moderate | +20 AIR to `group:ninja:hashirama_madara`: FORMATION / IDENTITY, Enabler only, rare |
| 6th Mizukage Chojuro (AW1) | High | High | High (enemy CC Res −30 to fire, FORMATION) | Moderate | P.DEF shield +70 team = rare capability, unverified on every channel; DoT +30 to Vanguards kept with its qualifier |
| Uchiha Sarada (AW1) | High | Moderate | — | Moderate | RID: team 40 + main-character 40 as two separate counters, never 80 |
| 7-tail Fuu / Hayate&Yugao (AW1) | Moderate / High | Moderate / Moderate | — / Moderate | Moderate | Defense Shield resistance 25 (self) = Damage **counter**, coverage 0/2 and 0/1 shield sources neutralized; absent at BASE |

## 17. Deviations from the analysis

1. **Qualified populations by qualification class** (`CATEGORY` vs `IDENTITY`), not by each
   qualifier kind: splitting nature/gender/role turned every enemy-qualified CC Resistance
   reduction (7 Ninjas) into a rare capability and erased Control (Chojuro's Control High of the
   prototype is recovered). Exact qualifiers stay on atoms.
2. **Template magnitude guard on recorded values**: templates rank the excess, but the ratio is
   `value / median` of the recorded population, not excess / median excess, which exaggerated
   compressed excesses (own AIR 85 vs typical 70 would have been Exceptional; it is High).
3. **Median template implemented** (prevalence ≥ 80 %) in addition to the mode template, as §8.2
   specifies (the prototype only had the mode).
4. **Enemy healing ↓ and enemy Aid ↓ are Damage counters** (threat-specific, like Heal Forbid),
   and specific CC resistances (seal, disable) are Anti-Control counters; the analysis matrix had
   them as axes.
5. **Event hits are capabilities**: direct/penetration hits and DoT application are listed with
   their channel but not scored, because only 22 of 89 skills are structured (scoring them would
   rank structured skills above text-only ones); the Penetration *buff* stays a Damage axis.
6. **A `GUARANTEED` tier** (STATIC only) was added because the analysis is ambiguous about
   formation-qualified contributions in "Base" (§8.5 vs §8.8); `BASE` includes them, labelled.
7. Status-carried stats become event atoms without an operation (their own populations).
8. **Effective carrier totals** (§7.1) were added on top of the analysis' lenses (requested at
   review): derived, unbanded, populations untouched.
9. **High needs `ratio > 1.0`** (user decision, §10.2); the analysis' ratio bound for High was
   inclusive (`ratio ≥ 1.0`).

## 18. Limits and open questions (unchanged, not resolved here)

* No weights between axes (they depend on `r = DEF/ATK`, `DR − AIR`, `FD − FDR`: §8.6 of the
  analysis); bands are per axis.
* Carrier totals (§7.1) are explanatory and carry no band of their own.
* ATK/DEF aura stacking, penetration resistance arithmetic, Kurotsuchi's ×1.3, Weaken Enemy Attack
  on DoT/Pierce, shields per source / vs Pierce / P vs S, floors (FDR, DEF, damage), Aid, Bloodline
  units, lost-HP scaling, ranking ties: all open (analysis §9), none encoded.
* CC application (45 Ninjas, text) is a future milestone; skills stay 67/89 text-only.
* 154 of 261 populations are rare (mostly event/conditional and qualified ones): expected with the
  current structuring.
* `ALLY_SELECTED` populations do not separate ranking from random selections.
* Unit-stage gear variants: discovery uses each set's highest recorded stage.

## 19. Validation

New tests: engine unit tests (`strategic::normalize`, 7), `crates/engine/tests/strategic_signals.rs`
(13, synthetic, incl. carrier totals: specialist vs generalist, breadth, templates, rare capabilities, scopes and single
targets, sums vs alternatives, awakenings ADD/REPLACE/REMOVE, lenses, tiers, Tempo/Control,
statuses, queries, hybrids), `crates/engine/tests/strategic_profiles.rs` (20, real catalogue, incl. carrier totals = engine ledger and the two thresholds: the
ten cases above, determinism, kinds never mixed, scope agreement with the static filter,
`resolve_ninja` provenance for every stage, Equipment cumulative units, Accessory pairs, Control
v1, text-only, queries), `crates/application/tests/strategic_profiles.rs` (2), ignored report
`crates/engine/tests/strategic_report.rs`. Workspace: 901 passed / 0 failed / 23 ignored (was 859 / 22); Clippy
`--workspace --all-targets -D warnings` and rustfmt clean; `git diff --check` clean. Frontend, Python and desktop suites are
not affected (no file there changed) and were not rerun.

## 20. Next milestone: Guided Discovery UI (implemented in [docs/43](43-guided-discovery-ui.md); list below kept as the original plan)

What remains, exactly:

1. Tauri commands over `application::strategic_profiles` (index cached per catalogue revision and
   invalidated with the snapshot) and TypeScript types for `EntityProfile` / `QueryMatch`.
2. Guided Discovery view: profile chips (AND, threshold Moderate/High), tier switch
   (Base/Potential), lens switch, kind filter (Ninja/Equipment/Accessory), results table ordered by
   `QueryMatch`.
3. Detail / "Why?": axes with contributions (population, n, percentile, ratio, band), shape,
   rare capabilities, counters with coverage, channels with unverified axes, not-evaluated text.
4. `Base | Current | Max` stage switch using `strategic_profile_at`.
5. Library integration (chips on cards) and help pages, if wanted.
6. Decide UI wording for the deviations above (qualification classes, Guaranteed tier, hybrid
   threshold) — the engine values are configurable.
