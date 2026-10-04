"""Regressions for evidence-backed `display_text` (see display_text.py).

Unit cases use small synthetic manifests; the package cases read the generated Intake package and are
skipped when it has not been generated. Yaksa, Truth-Seeking, Radiance and Izanami are concrete
regressions, not the scope of the rules.
"""
import collections
import json
import re
import unittest
from pathlib import Path
from unittest import mock

import display_text as dt
from intake_pipeline import Pipeline, REPO, read

PACKAGE = REPO / 'data/intake/package'
EXCEPTIONS = REPO / 'data/intake/display-text-exceptions.json'
CONFIRMATIONS = REPO / 'data/intake/display-label-confirmations.json'


def ns(clause, stat, status, label=None, value=None, **extra):
    """An Accessory-style normalized_stats row."""
    row = {'source_clause_raw': clause, 'stat': stat, 'normalization_status': status, 'unit': 'PERCENT',
           'value': value if value is not None else float(''.join(c for c in clause if c.isdigit() or c == '.')),
           'additional_trigger': 'NONE', 'stat_application': 'STATIC_BONUS_WHEN_REQUIREMENT_MET'}
    if label:
        row['source_label_raw'] = label
    row.update(extra)
    return row


def ss(raw_term, stat_id, value, status=None, **extra):
    """An Equipment-style static_stats row."""
    row = {'raw_term': raw_term, 'stat_id': stat_id, 'value': value, 'unit': 'PERCENT_POINTS',
           'target': 'WEARER', 'origin': 'IMAGE_ONLY', 'identity_interpretation_source': 'registry'}
    if status:
        row['normalization_status'] = status
    row.update(extra)
    return row


class Unit(unittest.TestCase):
    def setUp(self):
        self.pipeline = Pipeline.__new__(Pipeline)
        self.pipeline.stats = read(REPO / 'data/reference/stats.json')
        self.pipeline.aliases = Pipeline.build_aliases(self.pipeline.stats)
        self.pipeline.effect_occurrences = collections.Counter()

    def normalize(self, raw, rows_key, rows, others=(), mechanics=None, confirmations=()):
        bonus = {'raw_english_text': raw, rows_key: rows}
        if mechanics:
            bonus['mechanics'] = mechanics
        evidence = dt.LabelEvidence(confirmations)
        for other in list(others) + [bonus]:
            evidence.add_bonus(dt.manifest_rows(other, self.pipeline.stat_ids))
        rows = dt.manifest_rows(bonus, self.pipeline.stat_ids)
        # Built after the rows resolve: the conversion adds a few stats to its registry on first use.
        display, entry = dt.normalize_bonus(
            raw, rows, dt.mechanic_clauses(bonus), dt.Registry(self.pipeline.stats['stats'], self.pipeline.stats.get('display_groups', [])), evidence,
            len(mechanics or []))
        self.assertEqual(entry['source_text'], raw)
        return display, entry

    def codes(self, entry):
        return [p['code'] for p in entry['pending']]

    # --- the label is replaced, nothing else
    def test_confirmed_label_is_replaced_and_values_are_kept(self):
        display, entry = self.normalize(
            'Decrease enemy CC Rate +46%', 'normalized_stats',
            [ns('Decrease enemy CC Rate +46%', 'CC Resistance', 'USER_CONFIRMED', 'Decrease enemy CC Rate')])
        self.assertEqual(display, 'CC Resistance +46%')
        self.assertEqual(entry['replacements'][0]['stat_ids'], ['stat:control_resistance'])
        self.assertEqual(entry['replacements'][0]['tier'], 'row_status')
        self.assertEqual(entry['outcome'], 'normalized')

    def test_typographic_variants_need_no_confirmation(self):
        display, entry = self.normalize(
            'Avoid-Injury Rate +65%\nAvoid injury rate +10%', 'static_stats',
            [ss('Avoid-Injury Rate', 'stat:avoid_injury', 65), ss('Avoid injury rate', 'stat:avoid_injury', 10)])
        self.assertEqual(display, 'Avoid Injury Rate +65%\nAvoid Injury Rate +10%')
        self.assertEqual({r['tier'] for r in entry['replacements']}, {'typographic'})

    def test_final_dmg_and_final_dmg_reduction_stay_different_stats(self):
        display, _ = self.normalize(
            'Final DMG +35%\nFinal DMG reduction +20%', 'normalized_stats',
            [ns('Final DMG +35%', 'Final Damage', 'EXISTING_LOCAL_TERMINOLOGY', 'Final DMG'),
             ns('Final DMG reduction +20%', 'Final Damage Reduction', 'EXISTING_LOCAL_TERMINOLOGY', 'Final DMG reduction')])
        self.assertEqual(display, 'Final Damage +35%\nFinal Damage Reduction +20%')

    def test_increase_cc_rate_is_control_rate_never_cc_resistance(self):
        display, _ = self.normalize(
            'Increase CC Rate +25%\nDecrease enemy CC Rate +30%', 'normalized_stats',
            [ns('Increase CC Rate +25%', 'Control Rate', 'USER_CONFIRMED', 'Increase CC Rate'),
             ns('Decrease enemy CC Rate +30%', 'CC Resistance', 'USER_CONFIRMED', 'Decrease enemy CC Rate')])
        self.assertEqual(display, 'Control Rate +25%\nCC Resistance +30%')

    def test_numbers_are_never_altered(self):
        raw = 'Agility +25000, Attack +15%, Weaken enemy’s ATK +30%, Damage Rate +30%'
        display, _ = self.normalize(raw, 'static_stats', [
            ss('Agility', 'stat:agility', 25000), ss('Attack', 'stat:attack', 15),
            ss('Weaken enemy’s ATK', 'stat:weaken_enemy_attack', 30, 'USER_CONFIRMED'),
            ss('Damage Rate', 'stat:damage_rate', 30)])
        self.assertEqual(display, 'Agility +25000, Attack +15%, Weaken Enemy Attack +30%, Damage Rate +30%')
        self.assertEqual(dt.numbers(display), dt.numbers(raw))

    # --- labels that contain other labels, and layout wraps
    def test_overlapping_labels_are_assigned_to_their_own_clause(self):
        display, entry = self.normalize(
            'Bonus damage after attack +30%, Attack +10%, Damage Rate +15%', 'static_stats',
            [ss('Bonus damage after attack', 'stat:final_damage', 30), ss('Attack', 'stat:attack', 10),
             ss('Damage Rate', 'stat:damage_rate', 15)])
        self.assertEqual(display, 'Final Damage +30%, Attack +10%, Damage Rate +15%')
        self.assertEqual(entry['replacements'][0]['tier'], 'registry_alias')
        display, _ = self.normalize(
            'Attack +20%\nBonus Damage after Attack +20%', 'normalized_stats',
            [ns('Attack +20%', 'Attack', 'EXISTING_LOCAL_TERMINOLOGY', 'Attack'),
             ns('Bonus Damage after Attack +20%', 'Final Damage', 'CONFIRMED_VOCABULARY_OR_EXPLICIT_SOURCE', 'Bonus Damage after Attack')])
        self.assertEqual(display, 'Attack +20%\nFinal Damage +20%')

    def test_a_clause_without_a_clean_label_still_reserves_its_text(self):
        display, entry = self.normalize(
            'Attack +20%\nS. Attack +20% (can break limit)', 'normalized_stats',
            [ns('Attack +20%', 'Attack', 'CONFIRMED_VOCABULARY_OR_EXPLICIT_SOURCE', 'Attack'),
             ns('S. Attack +20% (can break limit)', 'stat:s_attack', 'CONFIRMED_VOCABULARY_OR_EXPLICIT_SOURCE')])
        self.assertEqual(display, 'Attack +20%\nS. Attack +20% (can break limit)')
        self.assertEqual(self.codes(entry), ['NO_CLEAN_LABEL'])

    def test_a_documented_parenthetical_is_kept_and_only_the_label_changes(self):
        row = ns('S. Attack +20% (can break limit)', 'stat:s_attack', 'CONFIRMED_VOCABULARY_OR_EXPLICIT_SOURCE',
                 cap_policy='CAN_BREAK_LIMIT_EXPLICIT_SOURCE')
        display, entry = self.normalize('Attack +20%\nS. Attack +20% (can break limit)', 'normalized_stats',
                                        [ns('Attack +20%', 'Attack', 'CONFIRMED_VOCABULARY_OR_EXPLICIT_SOURCE', 'Attack'),
                                         row])
        self.assertEqual(display, 'Attack +20%\nS.Attack +20% (can break limit)')
        self.assertEqual(entry['replacements'][0]['canonical_names'], ['S.Attack'])
        # An unknown cap policy or a different parenthetical is a real qualifier: literal.
        other = ns('S. Attack +20% (can break limit)', 'stat:s_attack', 'CONFIRMED_VOCABULARY_OR_EXPLICIT_SOURCE',
                   cap_policy='SOMETHING_ELSE')
        display, entry = self.normalize('S. Attack +20% (can break limit)', 'normalized_stats', [other])
        self.assertEqual((display, self.codes(entry)), ('S. Attack +20% (can break limit)', ['NO_CLEAN_LABEL']))

    def test_an_explicit_negation_field_is_benign_but_a_true_value_is_not(self):
        clause = 'Bonus damage after attack +30%'
        for flag, shown, codes in ((False, 'Final Damage +30%', []),
                                   (True, clause, ['QUALIFIER_CONTEXT'])):
            display, entry = self.normalize(
                clause, 'normalized_stats',
                [ns(clause, 'Final Damage', 'USER_CONFIRMED', 'Bonus damage after attack',
                    wording_after_attack_introduces_trigger=flag)])
            self.assertEqual((display, self.codes(entry)), (shown, codes))

    def test_a_source_typo_is_displayed_canonically_only_with_an_explicit_decision(self):
        clause = "Weekend enemies' ATK +25%"
        row = ns(clause, 'stat:weaken_enemy_attack', 'LOCAL_CONTEXTUAL_TYPO')
        display, entry = self.normalize(clause, 'normalized_stats', [row])
        self.assertEqual((display, self.codes(entry)), (clause, ['TYPO_OR_CONTEXTUAL_LABEL']))
        decision = [{'label': "Weekend enemies' ATK", 'stat_ids': ['stat:weaken_enemy_attack'], 'source': 'test decision'}]
        display, entry = self.normalize(clause, 'normalized_stats', [row], confirmations=decision)
        self.assertEqual(display, 'Weaken Enemy Attack +25%')
        self.assertEqual(entry['replacements'][0]['tier'], 'user_confirmation')
        # The decision names these stats only.
        wrong = ns(clause, 'stat:ignore_defense', 'LOCAL_CONTEXTUAL_TYPO')
        display, entry = self.normalize(clause, 'normalized_stats', [wrong], confirmations=decision)
        self.assertEqual(display, clause)

    def test_a_clause_decision_replaces_one_label_in_a_triggered_clause_and_nothing_else(self):
        raw = ('Decrease enemy CC Rate +30%\n'
               'After being attacked, increase all allies Success Rate of Immune Control +25% for 2 rounds')
        decision = {'from': 'Success Rate of Immune Control', 'to': 'CC Resistance',
                    'stat_ids': ['stat:control_resistance'], 'source': 'test decision'}
        rows = [ns('Decrease enemy CC Rate +30%', 'CC Resistance', 'USER_CONFIRMED', 'Decrease enemy CC Rate')]
        bonus = {'raw_english_text': raw, 'normalized_stats': rows}
        evidence = dt.LabelEvidence()
        evidence.add_bonus(dt.manifest_rows(bonus, self.pipeline.stat_ids))
        registry = dt.Registry(self.pipeline.stats['stats'], self.pipeline.stats.get('display_groups', []))
        display, entry = dt.normalize_bonus(raw, dt.manifest_rows(bonus, self.pipeline.stat_ids), [], registry, evidence,
                                            0, [decision])
        self.assertEqual(display, 'CC Resistance +30%\n'
                                  'After being attacked, increase all allies CC Resistance +25% for 2 rounds')
        self.assertEqual(entry['source_text'], raw)
        last = entry['replacements'][-1]
        self.assertEqual((last['kind'], last['tier'], last['canonical_names']), ('decided_clause', 'user_decision', ['CC Resistance']))
        # A decision that does not match exactly once is an error, never a silent no-op.
        with self.assertRaises(ValueError):
            dt.normalize_bonus(raw, dt.manifest_rows(bonus, self.pipeline.stat_ids), [], registry, evidence, 0,
                               [dict(decision, **{'from': 'Missing label'})])

    def test_a_label_wrapped_across_lines_is_replaced_and_source_keeps_its_break(self):
        raw = 'Decrease the success rate of\nenemy’s control skills +30%'
        display, entry = self.normalize(raw, 'normalized_stats', [
            ns(raw, 'CC Resistance', 'USER_CONFIRMED', 'Decrease the success rate of\nenemy’s control skills')])
        self.assertEqual(display, 'CC Resistance +30%')
        self.assertIn('\n', entry['source_text'])

    def test_wraps_are_joined_only_inside_a_clause_the_manifest_identifies(self):
        raw = ('Attack +20%\nAfter released a skill, makes 1\nrandom ally enter Shatter Storm\nstate for 2 rounds')
        rows = [ns('Attack +20%', 'Attack', 'EXISTING_LOCAL_TERMINOLOGY', 'Attack')]
        clause = [{'raw_source_clause': 'After released a skill, makes 1 random ally enter Shatter Storm state for 2 rounds'}]
        display, entry = self.normalize(raw, 'normalized_stats', rows, mechanics=clause)
        self.assertEqual(display, 'Attack +20%\nAfter released a skill, makes 1 random ally enter Shatter Storm state for 2 rounds')
        self.assertEqual(len(entry['unwrapped_lines']), 1)
        # No manifest clause: nothing is joined.
        display, entry = self.normalize(raw, 'normalized_stats', rows)
        self.assertEqual(display, raw)
        self.assertEqual(entry['probable_wraps_left'], 2)

    def test_real_line_separators_are_not_flattened(self):
        raw = ('Attack +20%\nAfter a skill, decreases enemy Assaulters Damage rate by 25% for 2 rounds\n'
               '(cannot be dispelled)')
        clause = [{'raw_source_clause': 'After a skill, decreases enemy Assaulters Damage rate by 25% for 2 rounds (cannot be dispelled)'}]
        display, entry = self.normalize(raw, 'normalized_stats',
                                        [ns('Attack +20%', 'Attack', 'EXISTING_LOCAL_TERMINOLOGY', 'Attack')], mechanics=clause)
        self.assertEqual(display, raw)
        self.assertEqual(entry['unwrapped_lines'], [])

    def test_non_static_clauses_stay_byte_for_byte(self):
        raw = ('Agility +35000, Chakra +35000, Decrease CC Rate +15%, Avoid injury rate +20%\n'
               'After a skill, decreases enemy Assaulters Damage rate by 25% for 2 rounds\n(cannot be dispelled)')
        display, entry = self.normalize(raw, 'static_stats', [
            ss('Agility', 'stat:agility', 35000), ss('Chakra', 'stat:chakra', 35000),
            ss('Decrease CC Rate', 'stat:control_resistance', 15), ss('Avoid injury rate', 'stat:avoid_injury', 20)])
        self.assertTrue(display.endswith(raw[raw.index('\nAfter a skill'):]))
        self.assertEqual(display.splitlines()[0], 'Agility +35000, Chakra +35000, CC Resistance +15%, Avoid Injury Rate +20%')
        self.assertTrue(any('After a skill' in part for part in entry['preserved_text']))

    # --- what must stay literal
    def test_review_rows_stay_literal(self):
        row = {'source_clause_raw': 'Decrease CC Rate +30%', 'value': 30, 'unit': 'PERCENT',
               'normalization_status': 'REVIEW', 'additional_trigger': 'NONE'}
        display, entry = self.normalize('Decrease CC Rate +30%\nAttack +30%', 'normalized_stats', [
            row, ns('Attack +30%', 'Attack', 'EXISTING_LOCAL_TERMINOLOGY', 'Attack')])
        self.assertEqual(display, 'Decrease CC Rate +30%\nAttack +30%')
        self.assertEqual(self.codes(entry), ['REVIEW_NO_STRUCTURED_MAPPING'])
        self.assertEqual(entry['outcome'], 'literal_pending')

    def test_rows_with_structured_qualifiers_stay_literal(self):
        display, entry = self.normalize(
            'Immune S. Block +20%', 'normalized_stats',
            [ns('Immune S. Block +20%', 'S.Block damage resistance', 'USER_CONFIRMED', 'Immune S. Block',
                damage_component='S_BLOCK_SPECIAL_COMPONENT')])
        self.assertEqual(display, 'Immune S. Block +20%')
        self.assertEqual(self.codes(entry), ['QUALIFIER_CONTEXT'])
        display, entry = self.normalize(
            'Increase ally CC Rate +20%', 'normalized_stats',
            [ns('Increase ally CC Rate +20%', 'Control Rate', 'USER_CONFIRMED_U09', 'Increase ally CC Rate',
                beneficiary={'selector': 'WEARER'})])
        self.assertEqual(display, 'Increase ally CC Rate +20%')

    def test_rows_without_their_own_status_need_corroboration_or_a_registry_alias(self):
        lone = [ss('Weaken ATK', 'stat:weaken_enemy_attack', 30)]
        display, entry = self.normalize('Weaken ATK +30%', 'static_stats', lone)
        self.assertEqual((display, self.codes(entry)), ('Weaken ATK +30%', ['LABEL_UNCORROBORATED']))
        confirmed = {'raw_english_text': 'Weaken ATK +10%', 'static_stats': [
            ss('Weaken ATK', 'stat:weaken_enemy_attack', 10, 'USER_CONFIRMED')]}
        display, entry = self.normalize('Weaken ATK +30%', 'static_stats', lone, others=[confirmed])
        self.assertEqual((display, entry['replacements'][0]['tier']), ('Weaken Enemy Attack +30%', 'corroborated'))
        # The same label confirmed for different stat ids is a contradiction, not corroboration.
        other = {'raw_english_text': 'Weaken ATK +10%', 'static_stats': [
            ss('Weaken ATK', 'stat:ignore_defense', 10, 'USER_CONFIRMED')]}
        display, entry = self.normalize('Weaken ATK +30%', 'static_stats', lone, others=[other])
        self.assertEqual((display, self.codes(entry)), ('Weaken ATK +30%', ['LABEL_CONTRADICTED']))

    def test_corroboration_is_for_the_exact_label_and_never_transitive(self):
        confirmed = {'raw_english_text': 'Weaken enemies ATK +10%', 'static_stats': [
            ss('Weaken enemies ATK', 'stat:weaken_enemy_attack', 10, 'USER_CONFIRMED')]}
        display, entry = self.normalize('Weaken ATK +30%', 'static_stats',
                                        [ss('Weaken ATK', 'stat:weaken_enemy_attack', 30)], others=[confirmed])
        self.assertEqual(display, 'Weaken ATK +30%')

    def test_an_explicit_confirmation_is_evidence_for_that_exact_label_and_stats_only(self):
        row = ss('Strat Def', 'stat:strategy_defense', 20)
        confirmation = [{'label': 'Strat Def', 'stat_ids': ['stat:strategy_defense'], 'source': 'test decision'}]
        display, entry = self.normalize('Strat Def +20%', 'static_stats', [row], confirmations=confirmation)
        self.assertEqual((display, entry['replacements'][0]['tier']), ('Strategy Defense +20%', 'user_confirmation'))
        self.assertEqual(entry['replacements'][0]['authority'], 'test decision')
        # Same label, different stat: contradiction. A lookalike label: no evidence.
        display, entry = self.normalize('Strat Def +20%', 'static_stats', [ss('Strat Def', 'stat:physical_defense', 20)],
                                        confirmations=confirmation)
        self.assertEqual((display, self.codes(entry)), ('Strat Def +20%', ['LABEL_CONTRADICTED']))
        display, entry = self.normalize('Strategy Def +20%', 'static_stats',
                                        [ss('Strategy Def', 'stat:strategy_defense', 20)], confirmations=confirmation)
        self.assertEqual((display, self.codes(entry)), ('Strategy Def +20%', ['LABEL_UNCORROBORATED']))

    # --- line wraps without a manifest clause text
    def test_wraps_of_the_only_non_static_mechanic_are_joined_but_real_separators_are_kept(self):
        rows = [ns('Attack +30%', 'Attack', 'EXISTING_LOCAL_TERMINOLOGY', 'Attack')]
        raw = 'Attack +30%\nAfter released a skill, puts 2\nrandom allies into Final DMG\nReduction(20%) for 2 rounds'
        display, entry = self.normalize(raw, 'normalized_stats', rows, mechanics=[{'trigger': 'AFTER_SKILL'}])
        self.assertEqual(display, 'Attack +30%\nAfter released a skill, puts 2 random allies into Final DMG Reduction(20%) for 2 rounds')
        self.assertEqual(entry['unwrapped_lines'][0]['tier'], 'single_manifest_mechanic')
        self.assertEqual(entry['source_text'], raw)
        # A parenthesis on its own line or a new sentence is a separator; ')' + lowercase is a wrap.
        raw = 'Attack +30%\nAfter a skill, decreases enemy Damage rate by 25% for 2 rounds\n(cannot be dispelled)'
        display, _ = self.normalize(raw, 'normalized_stats', rows, mechanics=[{'trigger': 'AFTER_SKILL'}])
        self.assertEqual(display, raw)
        raw = 'Attack +30%\nAfter be attacked, has 80% chance to makes 2 allies enter Bond State(10% rate)\nfor 2 rounds'
        display, _ = self.normalize(raw, 'normalized_stats', rows, mechanics=[{'trigger': 'AFTER_ATTACKED'}])
        self.assertTrue(display.endswith('Bond State(10% rate) for 2 rounds'))

    def test_without_exactly_one_recorded_mechanic_nothing_is_joined(self):
        rows = [ns('Attack +30%', 'Attack', 'EXISTING_LOCAL_TERMINOLOGY', 'Attack')]
        raw = 'Attack +30%\nAfter releasing skill, deal 55%\nPierce DMG to the enemy\nwith the lowest HP'
        for mechanics in (None, [{'a': 1}, {'b': 2}]):
            display, entry = self.normalize(raw, 'normalized_stats', rows, mechanics=mechanics)
            self.assertEqual(display, raw)
        self.assertEqual(entry['probable_wraps_left'], 1)

    # --- hand-curated bonuses (no manifest row): the bonus's own structured stats name the clause
    def curated(self, source, actions, others=()):
        evidence = dt.LabelEvidence()
        for other in others:
            evidence.add_bonus(dt.manifest_rows(other, self.pipeline.stat_ids))
        registry = dt.Registry(self.pipeline.stats['stats'], self.pipeline.stats.get('display_groups', []))
        effects = [{'trigger': 'ALWAYS', 'actions': [{'type': 'MODIFY_STAT', 'stat_id': s, 'value': v}
                                                      for s, v in actions]}]
        rows = dt.curated_rows(source, effects, registry, evidence)
        return dt.normalize_bonus(source, rows, [], registry, evidence)

    def test_curated_bonus_gets_canonical_names_from_its_own_structured_stats(self):
        confirmed = {'raw_english_text': 'Final DMG +10%', 'normalized_stats': [
            ns('Final DMG +10%', 'Final Damage', 'EXISTING_LOCAL_TERMINOLOGY', 'Final DMG')]}
        display, entry = self.curated(
            'Strategy Attack +15%, Final DMG +20%\nCC resistance+30%\nDamage rate +20%\nAttack +20%',
            [('stat:strategy_attack', 15), ('stat:final_damage', 20), ('stat:control_resistance', 30),
             ('stat:damage_rate', 20), ('stat:attack', 20)], others=[confirmed])
        self.assertEqual(display, 'Strategy Attack +15%, Final Damage +20%\nCC Resistance+30%\nDamage Rate +20%\nAttack +20%')
        self.assertEqual({r['tier'] for r in entry['replacements']}, {'corroborated', 'typographic'})

    def test_curated_clause_with_an_unknown_label_stays_literal(self):
        display, entry = self.curated('Damager Rate +40%', [('stat:damage_rate', 40)])
        self.assertEqual((display, entry['replacements']), ('Damager Rate +40%', []))
        # The number alone never names a stat: Attack 20 and Damage rate 20 do not swap.
        display, _ = self.curated('Damage rate +20%\nAttack +20%', [('stat:attack', 20), ('stat:damage_rate', 20)])
        self.assertEqual(display, 'Damage Rate +20%\nAttack +20%')

    # --- several stats from one label
    MULTI =[ns('Phy/Str. DEF +25%', 'Physical Defense', 'EXISTING_STRUCTURAL_DEFENSE_PAIR', 'Phy/Str. DEF'),
             ns('Phy/Str. DEF +25%', 'Strategy Defense', 'EXISTING_STRUCTURAL_DEFENSE_PAIR', 'Phy/Str. DEF'),
             ns('HP +10%', 'HP', 'EXISTING_LOCAL_TERMINOLOGY', 'HP')]

    def test_multi_stat_display_is_paused_until_the_attack_defense_decision(self):
        display, entry = self.normalize('Phy/Str. DEF +25%\nHP +10%', 'normalized_stats', self.MULTI)
        self.assertEqual(display, 'Phy/Str. DEF +25%\nHP +10%')
        self.assertEqual(self.codes(entry), ['MULTI_STAT_DISPLAY_PENDING'])

    def test_multi_stat_needs_one_explicit_row_per_stat_when_enabled(self):
        with mock.patch.object(dt, 'MULTI_STAT_DISPLAY', True):
            display, entry = self.normalize('Phy/Str. DEF +25%\nHP +10%', 'normalized_stats', self.MULTI)
        self.assertEqual(display, 'Physical Defense +25%, Strategy Defense +25%\nHP +10%')
        self.assertEqual(entry['replacements'][0]['kind'], 'multi_stat')
        self.assertEqual(entry['replacements'][0]['stat_ids'], ['stat:physical_defense', 'stat:strategy_defense'])

    def test_multi_stat_is_not_inferred_from_a_label_alone(self):
        row = ns('Strat/Phys Defense +30%', 'Strat/Phys Defense', 'SOURCE_LABEL_RETAINED', 'Strat/Phys Defense')
        display, entry = self.normalize('Strat/Phys Defense +30%', 'normalized_stats', [row])
        self.assertEqual((display, self.codes(entry)), ('Strat/Phys Defense +30%', ['MULTI_STAT_NOT_EXPLICIT']))

    GROUP = [{'group': 'group:defense', 'labels': ['Defense', 'Strat/Phys Defense', 'Phy/Str. DEF'],
              'source': 'test decision'}]

    def grouped(self, raw, rows, confirmations=()):
        bonus = {'raw_english_text': raw, 'normalized_stats': rows}
        evidence = dt.LabelEvidence(confirmations, self.GROUP)
        evidence.add_bonus(dt.manifest_rows(bonus, self.pipeline.stat_ids))
        groups = [{'id': 'group:defense', 'display_name': 'Defense',
                   'stat_ids': ['stat:physical_defense', 'stat:strategy_defense']}]
        return dt.normalize_bonus(raw, dt.manifest_rows(bonus, self.pipeline.stat_ids), [],
                                  dt.Registry(self.pipeline.stats['stats'], groups), evidence)

    def test_a_conjoint_defense_wording_reads_defense_and_mechanics_stay_two_stats(self):
        rows = [ns('Phy/Str. DEF +25%', 'Physical Defense', 'EXISTING_STRUCTURAL_DEFENSE_PAIR', 'Phy/Str. DEF'),
                ns('Phy/Str. DEF +25%', 'Strategy Defense', 'EXISTING_STRUCTURAL_DEFENSE_PAIR', 'Phy/Str. DEF')]
        display, entry = self.grouped('Phy/Str. DEF +25%', rows)
        self.assertEqual(display, 'Defense +25%')
        replacement = entry['replacements'][0]
        self.assertEqual((replacement['kind'], replacement['tier']), ('display_group', 'display_group'))
        self.assertEqual(replacement['stat_ids'], ['stat:physical_defense', 'stat:strategy_defense'])
        # A label-only wording that the conversion expands to both defenses reads Defense as well.
        row = ns('Strat/Phys Defense +30%', 'Strat/Phys Defense', 'SOURCE_LABEL_RETAINED', 'Strat/Phys Defense')
        self.assertEqual(self.grouped('Strat/Phys Defense +30%', [row])[0], 'Defense +30%')
        # The generic word itself is already the group's name.
        generic = [ns('Defense +20%', 'Physical Defense', 'USER_CONFIRMED', 'Defense'),
                   ns('Defense +20%', 'Strategy Defense', 'USER_CONFIRMED', 'Defense')]
        display, entry = self.grouped('Defense +20%', generic)
        self.assertEqual((display, entry['replacements']), ('Defense +20%', []))

    def test_a_display_group_never_covers_an_arbitrary_pair_of_stats(self):
        rows = [ns('Attack/Speed +25%', 'Attack', 'USER_CONFIRMED', 'Attack/Speed'),
                ns('Attack/Speed +25%', 'Speed', 'USER_CONFIRMED', 'Attack/Speed')]
        display, entry = self.grouped('Attack/Speed +25%', rows)
        self.assertEqual((display, self.codes(entry)), ('Attack/Speed +25%', ['MULTI_STAT_DISPLAY_PENDING']))
        # Physical + Strategy Defense named by a wording that is not a conjoint Defense label: literal.
        rows = [ns('Both defences +25%', 'Physical Defense', 'USER_CONFIRMED', 'Both defences'),
                ns('Both defences +25%', 'Strategy Defense', 'USER_CONFIRMED', 'Both defences')]
        display, _ = self.grouped('Both defences +25%', rows)
        self.assertEqual(display, 'Both defences +25%')

    def test_a_structured_decision_resolves_review_rows_of_its_definition_only(self):
        pipeline = Pipeline.__new__(Pipeline)
        pipeline.stats = read(REPO / 'data/reference/stats.json')
        pipeline.aliases = Pipeline.build_aliases(pipeline.stats)
        pipeline.decision_hits = collections.Counter()
        pipeline.effect_occurrences = collections.Counter()
        pipeline.decisions = [{'definition': 'accessory_set:x', 'clause': 'Decrease CC Rate +30%',
                               'stat_id': 'stat:control_resistance', 'value': 30, 'rows': 1, 'source': 'test'}]
        review = {'source_clause_raw': 'Decrease CC Rate +30%', 'stat': None, 'normalization_status': 'REVIEW',
                  'additional_trigger': 'NOT_INVENTED'}
        bonus = {'raw_english_text': 'Decrease CC Rate +30%\nAttack +30%', 'normalized_stats': [
            review, ns('Attack +30%', 'Attack', 'EXISTING_LOCAL_TERMINOLOGY', 'Attack')]}
        patched = pipeline.decided(bonus, 'accessory_set:x')
        self.assertEqual(pipeline.decision_hits[0], 1)
        effects, pending = pipeline.modifiers(patched['normalized_stats'], 'accessory_set:x', patched['raw_english_text'])
        self.assertEqual([(a['stat_id'], a['value']) for a in effects[0]['actions']],
                         [('stat:control_resistance', 30), ('stat:attack', 30)])
        self.assertEqual(pending, [])
        self.assertEqual(bonus['normalized_stats'][0]['stat'], None)      # the manifest copy is untouched
        # Another definition, or another clause, stays in REVIEW.
        self.assertIs(pipeline.decided(bonus, 'accessory_set:y'), bonus)
        other = {'raw_english_text': 'Decrease CC Rate +25%', 'normalized_stats': [dict(review, source_clause_raw='Decrease CC Rate +25%')]}
        self.assertIs(pipeline.decided(other, 'accessory_set:x'), other)

    def test_a_decided_row_is_displayed_as_cc_resistance(self):
        row = ns('Decrease CC Rate +30%', 'stat:control_resistance', 'USER_DECISION_2026_10_04', 'Decrease CC Rate')
        display, entry = self.normalize('Decrease CC Rate +30%', 'normalized_stats', [row])
        self.assertEqual((display, entry['replacements'][0]['tier']), ('CC Resistance +30%', 'row_status'))

    # --- stability
    def test_normalizing_an_already_normalized_text_changes_nothing(self):
        display, _ = self.normalize(
            'Final DMG +35%\nWeaken enemy’s DEF +30%', 'normalized_stats',
            [ns('Final DMG +35%', 'Final Damage', 'EXISTING_LOCAL_TERMINOLOGY', 'Final DMG'),
             ns('Weaken enemy’s DEF +30%', 'Ignore Defense', 'USER_CONFIRMED', 'Weaken enemy’s DEF')])
        again, entry = self.normalize(display, 'normalized_stats', [
            ns('Final Damage +35%', 'Final Damage', 'EXISTING_LOCAL_TERMINOLOGY', 'Final Damage'),
            ns('Ignore Defense +30%', 'Ignore Defense', 'USER_CONFIRMED', 'Ignore Defense')])
        self.assertEqual(again, display)
        self.assertEqual(entry['outcome'], 'unchanged')


@unittest.skipUnless((PACKAGE / 'display-normalization.json').exists(), 'Intake package not generated')
class GeneratedPackage(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.report = read(PACKAGE / 'display-normalization.json')
        cls.stats = read(PACKAGE / 'stats.json')
        cls.names = {s['id']: s['display_name'] for s in cls.stats['stats']}
        cls.entries = {(e['definition'], e['stage'], e['scope']): e for e in cls.report['bonuses']}
        cls.docs = {}
        for path in (PACKAGE / 'content').glob('*.json'):
            doc = read(path)
            if doc['kind'] in ('equipment_set_definition', 'accessory_set_definition'):
                cls.docs[doc['id']] = doc

    @staticmethod
    def bonuses(doc):
        nodes = [doc] + list(doc.get('variants') or [])
        for node in nodes:
            for b in node.get('set_bonuses') or []:
                yield b['stage'], 'set:%d' % b['required_pieces'], b
            for b in node.get('pair_bonuses') or []:
                yield b['stage'], 'pair:' + b['category'], b
            if node.get('full_set_bonus'):
                yield node['full_set_bonus']['stage'], 'full', node['full_set_bonus']

    def test_every_converted_bonus_is_reported_and_matches_its_content(self):
        seen = set()
        for ident, doc in self.docs.items():
            if ident in self.report['definitions_untouched']:
                continue
            for stage, scope, bonus in self.bonuses(doc):
                entry = self.entries[(ident, stage, scope)]
                seen.add((ident, stage, scope))
                self.assertEqual(bonus['source_text'], entry['source_text'])
                self.assertEqual(bonus['display_text'], entry['display_text'])
        self.assertEqual(seen, set(self.entries))
        self.assertEqual(len(seen), 421)
        self.assertEqual({e['origin'] for e in self.entries.values()}, {'intake'})

    def test_source_text_is_byte_identical_to_the_manifest(self):
        for area, folder in (('equipment', 'equipment'), ('accessories', 'accessories')):
            for path in (PACKAGE / 'evidence' / folder).glob('*.json'):
                manifest = read(path)
                doc = self.docs[path.stem.replace('_set_', '_set:', 1)]
                if doc['id'] in self.report['definitions_untouched']:
                    continue
                raws = []
                if area == 'equipment':
                    raws = [b['raw_english_text'] for s in manifest['stages'] for b in s.get('bonuses', s.get('set_bonuses', []))]
                else:
                    for s in manifest['snapshots']:
                        if manifest['entry_id'].endswith(':susano') and s['snapshot_id'] == 'SEPTEMBER_UNLABELLED':
                            continue
                        raws += [b['raw_english_text'] for b in s['pair_bonuses']]
                        if s.get('full_set_bonus'):
                            raws.append(s['full_set_bonus']['raw_english_text'])
                self.assertEqual(sorted(raws), sorted(b['source_text'] for _, _, b in self.bonuses(doc)), doc['id'])

    def test_every_static_wording_that_reduces_the_enemy_cc_rate_is_structured_as_cc_resistance(self):
        wording = re.compile(r"(?:decrease|reduce)\b[^\n,]*?\b(?:CC|control)\b|\bCC\s+resistance\b|control\s+resistance|"
                             r"(?:decrease|reduce)\s+(?:the\s+)?success\s+rate\s+of\s+enem", re.I)
        number = re.compile(r"(\d+(?:\.\d+)?)\s*%")
        trigger = re.compile(r"\b(after|when|if|enter|chance|random|state)\b", re.I)
        static = skipped = 0
        for ident, doc in self.docs.items():
            for stage, scope, bonus in self.bonuses(doc):
                text = re.sub(r'\n(?=[a-z])', ' ', bonus['source_text'])
                have = [a['value'] for e in bonus['effects'] if e['trigger'] == 'ALWAYS' for a in e['actions']
                        if a['type'] == 'MODIFY_STAT' and a['stat_id'] == 'stat:control_resistance']
                clauses = [c for line in text.split('\n') for c in re.split(r',\s+(?=[A-Z])', line) if wording.search(c)]
                values = []
                for clause in clauses:
                    nums = [float(n) for n in number.findall(clause)]
                    if len(nums) == 1 and not trigger.search(clause):
                        values.append(nums[0])
                        static += 1
                    else:
                        skipped += 1  # a trigger or a state: a different mechanic, never CC Resistance
                self.assertEqual(sorted(values), sorted(have), (ident, stage, scope, bonus['source_text']))
        # Summoning and Amenonuhoko were the six decided ones; the rest were already structured.
        self.assertEqual((static, skipped), (104, 3))

    def test_confirmed_labels_are_applied_where_decided_and_nowhere_else(self):
        shown = {e['source_text']: e['display_text'] for e in self.entries.values()}
        self.assertEqual(shown['Agility +20000, Damager Rate +40%, Reduce Final Damage Taken +30%'],
                         'Agility +20000, Damage Rate +40%, Final Damage Reduction +30%')
        self.assertEqual(shown['Agility +18000, Avoid-Injury Rate +30%, Reduce CC Rate +30%'],
                         'Agility +18000, Avoid Injury Rate +30%, CC Resistance +30%')
        # S.Attack is a stat of its own: it is shown with its registered name, never as Strategy Attack.
        self.assertEqual(shown['Agility +10000, S Attack Rate +35%, Damage Rate +30%'],
                         'Agility +10000, S.Attack +35%, Damage Rate +30%')
        self.assertIn('Weaken Enemy Attack +30%', shown['Agility +35000, Attack +10%, Damage Rate +20%, Weaken ATK +30%\n'
                                                       'After released skill, put 1 random ally into Super Armor state for 2 rounds'])

    def test_numbers_change_only_by_explicit_multi_stat_expansion(self):
        for entry in self.entries.values():
            multi = [r for r in entry['replacements'] if r['kind'] == 'multi_stat']
            if not multi:
                self.assertEqual(dt.numbers(entry['display_text']), dt.numbers(entry['source_text']))
            else:
                extra = sum(len(dt.numbers(r['from'])) * (len(r['stat_ids']) - 1) for r in multi)
                self.assertEqual(len(dt.numbers(entry['display_text'])), len(dt.numbers(entry['source_text'])) + extra)

    def test_a_replacement_names_exactly_the_stats_the_effects_use(self):
        for (ident, stage, scope), entry in self.entries.items():
            doc = self.docs[ident]
            bonus = next(b for s, sc, b in self.bonuses(doc) if (s, sc) == (stage, scope))
            used = {a['stat_id'] for e in bonus['effects'] for a in e['actions'] if a['type'] == 'MODIFY_STAT'}
            for r in entry['replacements']:
                if r['kind'] == 'display_group':
                    group = next(g for g in self.stats['display_groups'] if g['display_name'] == r['canonical_names'][0])
                    self.assertEqual(sorted(r['stat_ids']), sorted(group['stat_ids']))
                else:
                    self.assertEqual(r['canonical_names'], [self.names[i] for i in r['stat_ids']])
                self.assertLessEqual(set(r['stat_ids']), used, (ident, stage, scope, r))
                self.assertTrue(all(name in entry['display_text'] for name in r['canonical_names']))
                self.assertIn(r['tier'], {'typographic', 'row_status', 'explicit_group', 'explicit_rows',
                                          'corroborated', 'registry_alias', 'user_confirmation', 'display_group',
                                          'user_decision'})

    def test_deriving_the_display_again_from_the_evidence_gives_the_same_text(self):
        pipeline = Pipeline.__new__(Pipeline)
        pipeline.stats = read(REPO / 'data/reference/stats.json')
        pipeline.aliases = Pipeline.build_aliases(pipeline.stats)
        registry = dt.Registry(self.stats['stats'], self.stats.get('display_groups', []))
        identities = read(REPO / 'data/intake/identity-map.json')
        curated = set(identities['equipment']) | set(identities['accessories'])
        manifests = []
        for area in ('equipment', 'accessories'):
            for path in sorted((PACKAGE / 'evidence' / area).glob('*.json')):
                manifests.append((area, read(path)))

        def bonuses(area, d):
            if area == 'equipment':
                for s in d['stages']:
                    for b in s.get('bonuses', s.get('set_bonuses', [])):
                        yield b
            else:
                for s in d['snapshots']:
                    if d['entry_id'].endswith(':susano') and s['snapshot_id'] == 'SEPTEMBER_UNLABELLED':
                        continue
                    yield from s['pair_bonuses']
                    if s.get('full_set_bonus'):
                        yield s['full_set_bonus']
        pipeline.identities = read(REPO / 'data/intake/identity-map.json')
        pipeline.decisions = None
        pipeline.decision_hits = collections.Counter()

        def decided(area, d, b):
            return pipeline.decided(b, pipeline.accessory_id(d), False) if area == 'accessories' else b
        evidence = dt.LabelEvidence.from_file(CONFIRMATIONS)
        for area, d in manifests:
            for b in bonuses(area, d):
                evidence.add_bonus(dt.manifest_rows(decided(area, d, b), pipeline.stat_ids))
        derived = collections.Counter()
        clause_decisions = read(REPO / 'data/intake/display-clause-decisions.json')['decisions']
        for area, d in manifests:
            if (d.get('slug') or d.get('entry_id')) in curated:
                continue
            owner = pipeline.accessory_id(d) if area == 'accessories' else None
            for b in bonuses(area, d):
                b = decided(area, d, b)
                mechanics = sum(len(b.get(k) or []) for k in ('mechanics', 'effects', 'other_effects_mechanics'))
                mine = [c for c in clause_decisions if c['definition'] == owner and c['source_text'] == b['raw_english_text']]
                display, _ = dt.normalize_bonus(b['raw_english_text'], dt.manifest_rows(b, pipeline.stat_ids),
                                                dt.mechanic_clauses(b), registry, evidence, mechanics, mine)
                derived[(b['raw_english_text'], display)] += 1
        reported = collections.Counter((e['source_text'], e['display_text'])
                                       for e in self.entries.values() if e['origin'] == 'intake')
        self.assertEqual(derived, reported)

    # --- concrete regressions
    def pair(self, ident, category, stage='BASE'):
        doc = self.docs[ident]
        return next(b for s, sc, b in self.bonuses(doc) if (s, sc) == (stage, 'pair:' + category))

    def test_yaksa_shows_the_canonical_name_and_keeps_the_source(self):
        pair = self.pair('accessory_set:yaksa', 'FORCE')
        self.assertEqual(pair['source_text'], 'Decrease enemy CC Rate +46%')
        self.assertEqual(pair['display_text'], 'CC Resistance +46%')

    def test_truth_seeking_r1_shows_final_damage_and_ignore_defense(self):
        pair = self.pair('accessory_set:truth_seeking', 'FORCE', 'R1')
        self.assertEqual(pair['source_text'], 'Final DMG +35%\nWeaken enemy’s DEF +30%')
        self.assertEqual(pair['display_text'], 'Final Damage +35%\nIgnore Defense +30%')
        # Equipment of the same set: Final DMG is Final Damage there too.
        shown = [b['display_text'] for _, _, b in self.bonuses(self.docs['equipment_set:truth_seeking'])]
        self.assertTrue(any('Final Damage +15%' in s for s in shown))

    def test_curated_sets_with_their_own_text_are_untouched(self):
        self.assertTrue({'accessory_set:radiance', 'accessory_set:izanami', 'accessory_set:senju',
                         'equipment_set:yin_yang'} <= set(self.report['definitions_untouched']))
        for name, example in (('accessory_set:radiance', 'radiance'), ('accessory_set:izanami', 'izanami')):
            curated = read(REPO / 'data/examples/accessories' / (example + '.json'))
            self.assertEqual(self.docs[name]['pair_bonuses'], curated['pair_bonuses'])

    def test_curated_examples_carry_the_derived_display_and_keep_their_source(self):
        # Senju Accessories and Yin-Yang Equipment had no display_text; apply_curated_display.py wrote one
        # into the seed files. The package carries exactly those files' bonuses, and the derivation
        # (from each bonus's own structured stats plus confirmed labels) reproduces them.
        pipeline = Pipeline.__new__(Pipeline)
        pipeline.stats = read(REPO / 'data/reference/stats.json')
        pipeline.aliases = Pipeline.build_aliases(pipeline.stats)
        evidence = dt.LabelEvidence.from_file(CONFIRMATIONS)
        for path in sorted([*(PACKAGE / 'evidence' / 'equipment').glob('*.json'),
                            *(PACKAGE / 'evidence' / 'accessories').glob('*.json')]):
            manifest = read(path)
            area = path.parent.name
            if area == 'equipment':
                bonuses = [b for s in manifest['stages'] for b in s.get('bonuses', s.get('set_bonuses', []))]
            else:
                bonuses = [b for s in manifest['snapshots'] for b in s['pair_bonuses']
                           + ([s['full_set_bonus']] if s.get('full_set_bonus') else [])]
            for b in bonuses:
                evidence.add_bonus(dt.manifest_rows(b, pipeline.stat_ids))
        registry = dt.Registry(self.stats['stats'], self.stats.get('display_groups', []))
        checked = 0
        for name, example in (('accessory_set:senju', 'accessories/senju'), ('equipment_set:yin_yang', 'equipment/yin_yang')):
            seed = read(REPO / 'data/examples' / (example + '.json'))
            for (_, _, packaged), (_, _, original) in zip(self.bonuses(self.docs[name]), self.bonuses(seed)):
                self.assertEqual(packaged['display_text'], original['display_text'])
                rows = dt.curated_rows(original['source_text'], original['effects'], registry, evidence)
                derived, _ = dt.normalize_bonus(original['source_text'], rows, [], registry, evidence)
                self.assertEqual(original['display_text'], derived)
                checked += 1
        self.assertEqual(checked, 11)
        shown = {b['source_text']: b['display_text'] for _, _, b in self.bonuses(self.docs['accessory_set:senju'])}
        self.assertEqual(shown['Crit Rate +25% (can surpass limit)\nCC resistance +30%'],
                         'Crit Rate +25% (can surpass limit)\nCC Resistance +30%')
        shown = [b['display_text'] for _, _, b in self.bonuses(self.docs['equipment_set:yin_yang'])]
        self.assertTrue(any('Final Damage +20%' in s and 'Damage Rate' in s for s in shown))
        self.assertTrue(any('Weaken Enemy Attack +30%' in s for s in shown))

    def test_the_three_reviewed_exceptions_read_canonically_and_keep_their_source(self):
        cases = {
            ('accessory_set:baryon', 'Bonus damage after attack'): ('Final Damage +30%', 'Weaken Enemy Attack +25%'),
            ('accessory_set:kirigakure', "Weekend enemies' ATK"): ('Weaken Enemy Attack +25%', 'Avoid Injury Rate +30%'),
            ('accessory_set:kirigakure', 'S. Attack +20% (can break limit)'): ('S.Attack +20% (can break limit)',
                                                                           'Attack +20%')}
        for (definition, needle), shown in cases.items():
            found = [b for _, _, b in self.bonuses(self.docs[definition]) if needle in b['source_text']]
            self.assertEqual(len(found), 1, (definition, needle))
            self.assertIn(needle, found[0]['source_text'])
            self.assertNotIn(needle, found[0]['display_text'])
            for text in shown:
                self.assertIn(text, found[0]['display_text'])

    def test_guard_agility_reads_cc_resistance_in_its_triggered_clause_and_keeps_its_source(self):
        found = [(b['source_text'], b['display_text']) for _, _, b in self.bonuses(self.docs['accessory_set:guard'])
                 if 'Immune Control' in b['source_text']]
        self.assertEqual(len(found), 1)
        source, display = found[0]
        self.assertIn('Success Rate of Immune Control +25% for 2 rounds', source)
        self.assertEqual(display, 'CC Resistance +30%\nAfter being attacked, increase all allies CC Resistance +25% for 2 rounds')
        # Reanimated is still undecided: its wording is untouched.
        reanimated = [b['display_text'] for _, _, b in self.bonuses(self.docs['accessory_set:reanimated'])
                      if 'Immune Control' in b['source_text']]
        self.assertEqual(reanimated, ['Control Rate +20%\nAfter release skill, decrease enemies Immune Control Rate by 25% for 2 rounds'])

    def test_every_clause_still_pending_has_a_real_mechanical_nuance(self):
        # The qualifier cases (S.Block, Seal, Disable, ally) keep their wording until each is reviewed.
        reviewed = read(EXCEPTIONS)['exceptions']
        self.assertEqual({e['code'] for e in reviewed}, {'QUALIFIER_CONTEXT'})
        self.assertEqual(len(reviewed), 11)

    def test_pending_clauses_match_the_reviewed_snapshot(self):
        reviewed = read(EXCEPTIONS)['exceptions']
        self.assertEqual(dt.exceptions(self.report), reviewed,
                         'Pending display clauses changed: review them, then regenerate '
                         'data/intake/display-text-exceptions.json')
        # Rows the policy knows are doubtful never silently become canonical.
        codes = {e['code'] for e in reviewed}
        self.assertIn('QUALIFIER_CONTEXT', codes)
        # The REVIEW rows were decided and no label is left without evidence or a decision.
        self.assertFalse(codes & {'REVIEW_NO_STRUCTURED_MAPPING', 'LABEL_UNCORROBORATED', 'MULTI_STAT_DISPLAY_PENDING'})
        for e in reviewed:
            entry = self.entries[(e['definition'], e['stage'], e['scope'])]
            self.assertIn(e['clause'] or e['label'], entry['display_text'].replace('\n', ' ') + entry['source_text'])


if __name__ == '__main__':
    unittest.main()
