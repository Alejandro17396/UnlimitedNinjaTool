"""Semantic regressions for the bounded permanent-stat conversion grammar."""
import collections
import unittest
from intake_pipeline import Pipeline, REPO, read


class PermanentStats(unittest.TestCase):
    def setUp(self):
        self.pipeline = Pipeline.__new__(Pipeline)
        self.pipeline.stats = read(REPO / 'data/reference/stats.json')
        self.pipeline.aliases = {}
        self.pipeline.effect_occurrences = collections.Counter()

    def values(self, text):
        effects = self.pipeline.static_line(text, 'ninja:test')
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
        rows = self.values('Increases self Force, Chakra and HP by 60%, speed by 90%.')
        self.assertEqual({r[1]:r[2] for r in rows}, {'stat:force':60,'stat:chakra':60,'stat:hp':60,'stat:speed':90})
        self.assertEqual(self.values('Increases self Force, Chakra and HP.'), [])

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
