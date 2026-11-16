"""Semantic regressions for the bounded permanent-stat conversion grammar."""
import collections
import json
import unittest
from intake_pipeline import Pipeline, REPO, read
from ninja_semantics import interpret_opening_attributes


class PermanentStats(unittest.TestCase):
    def setUp(self):
        self.pipeline = Pipeline.__new__(Pipeline)
        self.pipeline.stats = read(REPO / 'data/reference/stats.json')
        self.pipeline.aliases = {}
        self.pipeline.effect_occurrences = collections.Counter()

    def values(self, text, *, opening=False):
        effects = self.pipeline.static_line(text, 'ninja:test')
        if opening:
            interpret_opening_attributes({'name':'Talent','original_text':{'text':text},'effects':effects})
        return [(e['target'], a['stat_id'], a['value'], a.get('cap_policy'))
                for e in effects for a in e['actions'] if a['type'] == 'MODIFY_STAT']

    def test_compound_percentages_have_distinct_values(self):
        rows = self.values("Increases all allies' speed by 115% and hp by 30%.")
        self.assertEqual([(r[1], r[2]) for r in rows], [('stat:speed',115), ('stat:hp',30)])
        self.assertTrue(all(r[0]['side'] == 'ALLY' and r[0]['include_self'] for r in rows))

    def test_mixed_targets_are_not_collapsed_onto_self(self):
        rows = self.values("Decreases enemies' block rate by 35%, and self block rate by 50%.")
        self.assertEqual(len(rows), 2)
        self.assertEqual(rows[0][0]['side'], 'ENEMY')
        self.assertEqual(rows[0][2], -35)
        self.assertEqual(rows[1][0]['side'], 'SELF')
        self.assertEqual(rows[1][2], -50)

    def test_grouped_attributes_share_only_the_explicit_percentage(self):
        rows = self.values('Increases self Force, Chakra and HP by 60%, speed by 90%.', opening=True)
        self.assertEqual({r[1]:r[2] for r in rows}, {'stat:force':60,'stat:chakra':60,'stat:power':60,'stat:speed':90})
        self.assertEqual(self.values('Increases self Force, Chakra and HP.', opening=True), [])

    def test_immunity_does_not_become_control_rate(self):
        rows = self.values('Increases self block rate by 30% (can exceed cap). Immune to blind.')
        self.assertEqual([(r[1],r[2],r[3]) for r in rows], [('stat:block_rate',30,'CAN_EXCEED_CAP')])
        self.assertEqual(self.values('Increases self speed by 90%, immune to 100% control rate.'),
                         [({'side':'SELF','selection':'ALL'},'stat:speed',90,None),
                          ({'side':'SELF','selection':'ALL'},'stat:control_resistance',100,None)])

    def test_contextual_and_unrepresented_targets_remain_documented(self):
        for text in ['Increases self attack by 20% after releasing skill.',
                     "Increases unknown family allies' control resistance by 20%."]:
            self.assertEqual(self.values(text), [])
        self.assertEqual(self.values("Increases male allies' attack by 25%.")[0][0]['genders'], ['MALE'])
        self.assertEqual(self.values("Increases Naruto allies' control resistance by 20%.")[0][0]['character_group_ids'], ['group:ninja:naruto'])

    def test_resistance_to_ignore_defense_is_not_ignore_defense(self):
        rows = self.values('Increases self control resistance by 25%, resistance to ignore defense by 40%.')
        self.assertEqual([(r[1],r[2]) for r in rows], [('stat:control_resistance',25),
                         ('stat:resistance_to_ignore_defense',40)])


class ReleaseDate(unittest.TestCase):
    def test_game_release_is_independent_of_message_date_and_batch_year(self):
        row = {'release_year':2020, 'release_month':1, 'posted_at':'2025-10-16'}
        self.assertEqual(Pipeline.release_date(row, {'release_year':2020, 'release_month':1}),
                         {'release_year':2020, 'release_month':1})
        for manifest in [{'release_year':2026, 'release_month':1},
                         {'release_year':2020, 'release_month':2}, {}]:
            with self.assertRaises(ValueError): Pipeline.release_date(row, manifest)
        for value in [None, True, '2020', 0, 10000]:
            with self.assertRaises(ValueError):
                Pipeline.release_date({'release_year':value,'release_month':1},
                                      {'release_year':value,'release_month':1})


class SetMechanics(unittest.TestCase):
    def test_susanoo_keeps_the_intake_records_in_both_packages(self):
        base = REPO/'data/intake/package'
        source = read(base/'evidence/accessories/accessory_set_susano.json')
        snapshots = [s for s in source['snapshots'] if s['snapshot_id'] != 'SEPTEMBER_UNLABELLED']
        for package in (base, REPO/'data/intake/2026-11-13-update/package'):
            doc = read(package/'content/accessory_set_susano.json')
            versions = [doc, *doc['variants']]
            self.assertEqual(len(versions), len(snapshots))
            for stage, version, snapshot in zip(('BASE','R1'), versions, snapshots, strict=True):
                pair = next(b for b in version['pair_bonuses'] if b['category'] == 'AGILITY')
                original = next(b for b in snapshot['pair_bonuses'] if b['attribute_family'] == 'AGILITY')
                self.assertEqual(pair['stage'], stage)
                self.assertEqual(json.loads(pair['documented_mechanics_json']), {'mechanic':original['mechanic']})
                full = version['full_set_bonus']
                root = json.loads(full['documented_mechanics_json'])
                for key in ('normalized_trigger','resolution_order','normalized_selector','normalized_damage','basis_owner'):
                    self.assertEqual(root[key], snapshot['full_set_bonus'][key])
                for bonus in (pair, full):
                    self.assertTrue(all(e['trigger'] == 'ALWAYS' for e in bonus['effects']))

    def test_crystalys_grants_match_the_four_piece_source_once_per_stage(self):
        base = REPO/'data/intake/package'
        source = read(base/'evidence/equipment/equipment_set_crystalys.json')
        for package in (base, REPO/'data/intake/2026-11-13-update/package'):
            doc = read(package/'content/equipment_set_crystalys.json')
            ids = set()
            for stage, version, original in zip(('BASE','R2'), [doc,*doc['variants']], source['stages'], strict=True):
                bonus = next(b for b in version['set_bonuses'] if b['required_pieces'] == 4)
                evidence = next(b for b in original['bonuses'] if b['required_piece_count'] == 4)
                self.assertEqual(bonus['stage'], stage)
                self.assertEqual(bonus['source_text'], evidence['raw_english_text'])
                self.assertEqual(json.loads(bonus['documented_mechanics_json'])['effects'], evidence['effects'])
                rule, = [e for e in bonus['effects'] if e['trigger'] != 'ALWAYS']
                ids.add(rule['id'])
                self.assertEqual(rule['source_text'], evidence['effects'][0]['raw_text'])
                self.assertEqual((rule['trigger'], rule['resolution_timing'], rule['calculation_support']),
                                 ('ON_SKILL', 'AFTER_SKILL', 'NONE'))
                self.assertEqual(rule['target'], {'side':'ALLY','selection':'ALL','roles':['SUPPORT'],'include_self':True})
                self.assertEqual(rule['actions'], [{'type':'APPLY_STATUS','status_id':'status:strong',
                                                    'duration_rounds':2,'magnitude':10}])
                self.assertEqual(rule['lifetime'], {'type':'TIMED','duration_rounds':2})
                self.assertNotIn('chance', rule)
                self.assertNotIn('chance_scope', rule)
            self.assertEqual(len(ids), 2)


class PackageHygiene(unittest.TestCase):
    def test_provenance_paths_lose_the_profile_prefix_and_nothing_else(self):
        from intake_pipeline import redact_local_paths
        source = {'a': 'C:\\Users\\Someone\\Downloads\\image (4).png',
                  'b': ['C:\\Users\\Someone\\Documents\\UnlimitedNinjaIntake\\pilot\\x.png', 'plain text', 7]}
        self.assertEqual(redact_local_paths(source), {
            'a': '<local>\\Downloads\\image (4).png',
            'b': ['<local>\\UnlimitedNinjaIntake\\pilot\\x.png', 'plain text', 7]})

    def test_no_generated_json_carries_a_machine_specific_path(self):
        package = REPO / 'data/intake/package'
        offenders = [str(p.relative_to(package)) for p in package.rglob('*.json')
                     if 'assets' not in p.relative_to(package).parts[:1]
                     and ('C:\\\\Users' in p.read_text(encoding='utf-8') or 'scratchpad' in p.read_text(encoding='utf-8'))]
        self.assertEqual(offenders, [])


if __name__ == '__main__':
    unittest.main()
