# Ninja catalogue semantics

The Intake converter binds the recipient of each permanent clause before recognizing stats.
`water, fire and thunder chakra allies` is an allied recipient with three Nature alternatives;
`chakra` in that noun phrase is never passed to the stat matcher. Conversely, the coordinated
attributes in `Increase self agility, chakra and HP by 60%` retain Chakra as a real stat.
The source strings and original ability descriptions remain literal evidence.

A new recipient replaces role and Nature constraints; only grammatical side and an elided stat
can be inherited. Multiple explicit modifiers each become an action. Ordered role/value lists
such as `vanguard/assaulter/support ... 25/50/30%` map in textual order, including shared `%` units.
Postposed recipients govern the complete coordination. Unsupported recipient descriptions are
reported instead of discarded to produce a universal effect. `inactivated`/`unactivated` map to
Nature NONE; the obvious contextual `Eerth` typo maps to EARTH without rewriting evidence.

Percentual control-immunity translations share `stat:control_resistance`. An own immunity
sentence has SELF scope; a numeric coordinated immunity within an allied modifier retains that
clause's allied selector. Categorical immunities use `ADD_IMMUNITY` with a `mechanic_id` and no
numeric value; they are independently evaluable and filterable and do not imply CC +100%.
Ambiguous categorical recipients and unresolved numeric resistances remain in the audit.

Enemy Control Rate reductions keep their original `MODIFY_STAT stat:control_rate` action and
negative points. `engine::defensive` derives a positive CC equivalence with its original enemy
selector, source effect and allied recipients. Universal reductions contribute once even without
an instantiated enemy; an optional `ProfileNinja.opponent` with role/Nature permits the matching
restricted equivalence. An absent qualifier does not mean Nature NONE and never broadens a
restricted effect. The Ninja Generator carries the same context through preflight and generated
builds. Formation applies each source once, using each recipient's opponent context. Static
filter scopes expose the corresponding restrictions in their identifiers and criteria. Raw
evaluation and display DTOs retain the equivalence evidence alongside the literal effect.

The new stat identities are `physical_defense_shield`, `strategy_defense_shield`,
`crit_damage_resistance` and `dot_damage`. Shields use additive percentage points, with explicit
`SHIELD_REFERENCE_DEFENSE` relationships to Physical/Strategy Defense. The reference is not a
certified combat formula. Continuous Recovery retains the existing `stat:healing_rate` identity;
Heal Rate/Healing Rate are aliases. `stat:dot_damage` actions may declare `dot_types: [status IDs]`;
this metadata is supported by the engine and filters rather than treated as an unknown extension.
Categorical immunities and DoT-type declarations do not assert a complete combat simulation.

Normal regeneration remains `tools/intake_pipeline.py`; definitions are not manually patched.
`tools/audit_ninja_semantics.py` compares all Ninja actions, targets and original ability text with
a preserved baseline and verifies real Chakra, evidence, source hashes and unchanged gear.
See [the generated audit](reports/2026-10-05-correccion-semantica-ninjas.md) and its JSON for the full
per-Ninja inventory and pending decisions. Existing status-help inventory hashes are refreshed
only after confirming the original text and its occurrence paths are unchanged.

Second pass (2026-10-05): `data/reference/ninja-selectors.json` is the editorial source for
gender per ID and curated group membership. Import-time aliases never participate in runtime
targeting. Definitions carry `gender` and `character_group_ids`; Actor construction copies them
and the shared selector checks them. Empty pending groups match no actor. Gender-qualified
filter scopes are distinct from universal scopes. Opponent qualification can also include gender.

`stat:weaken_enemy_attack` is bearer-local immunity to enemy Attack; it is not Attack Reduction
Resistance and never modifies an enemy's global Attack. `engine::combat_mechanics` supplies
confirmed local formulas for that immunity, multiplicative Penetration Resistance, Crit/Counter,
and Aid distribution, plus protection-bypass/absolute-immunity inspection. Declarative
`StatCatalogue.combat_rules` records their dependencies and timing. This does not schedule a
complete combat or roll event probabilities. Highest-HP Aid ties remain explicitly unresolved.

Penetration/Pierce uses `DamageAction::Pierce` for explicit ability components, with the source's
Attack basis, recipients, chance and event. Persistent coefficient buffs and resistance have
separate stat identities. DoT remains a distinct turn-start component. Immunity to Super Dodge
is offensive bypass, distinct from `APPLY_STATUS` granting its protection.

Confirmed `ON_BEING_ATTACKED` cleanse clauses are separate from subsequent unconditional
immunities. Explicit skill modifiers in the confirmed Counter/Aid/gender families retain their
duration; absent duration uses `Lifetime::Unspecified`, never a permanent lifetime. Sai's S.Block
keeps its source's PvP condition. Miko Shion's S.Crit/S.Block damage-reduction identity is a
separate review item. See [the second audit](reports/2026-10-05-segunda-tanda-ninjas.md).

Static-clause pass (2026-10-06, before Strategic Profiles; package `2026.10.06-catalogue-fixes`):
`When (this ninja is) in battle, ...` is the ordinary while-source-active aura (Kurotsuchi, Urashiki).
`Born with X% a and Y% b` is a list of SELF modifiers: a passive own contribution while the Ninja is
active, never a change to the definition's base attributes (user-confirmed); an item may only carry `(can exceed cap)`
(`cap_policy: CAN_EXCEED_CAP`), any other parenthetical (Sai's PvE exclusion) keeps its own
condition grammar. `All allies ignore X% enemy defenses` is team `stat:ignore_defense`.
`Increases the <stat> of the lowest/highest hp ally` is one ranked ally (`LOWEST`/`HIGHEST`,
`quantity 1`, `CURRENT_HP`): `static_blocker` keeps it out of totals and filters, never a team aura.
The game's tie-break between allies with exactly the same lowest HP is unknown and deliberately not modelled
(not assumed random); the capability itself is "+50 Avoid Injury to one lowest-HP ally".
Resistance to Defense Shield is its own bearer stat `stat:defense_shield_resistance` with the
declarative rule `mechanic:defense_shield_resistance`: it subtracts percentage points from the enemy
P/S shield coefficient (70 - 25 = 45, never 70 x 0.75). User-confirmed (2026-10-06): sources stack
additively (+25 and +25 = +50) and there is no floor at 0 (shield 20 - resistance 25 = -5). Shields are not
executed by the engine yet; the rule documents the semantics for that implementation. Jigen's Wedge·Absorption targets `group:ninja:hashirama_madara`
(the reserved `ninja:hashirama_madara` ID never matched the real Hashirama-Madara). Uchiha Sarada's
AW1 was already `is_main_character` and unchanged.
