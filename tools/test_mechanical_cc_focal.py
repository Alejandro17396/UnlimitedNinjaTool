"""Focused verification of proposed B adjustments; no production or catalogue edits."""
import copy
import importlib.util
import json
from pathlib import Path
import unittest

spec = importlib.util.spec_from_file_location('cc_focal', Path(__file__).with_name('analyse-mechanical-cc-focal.py'))
f = importlib.util.module_from_spec(spec)
spec.loader.exec_module(f)


class FocusedCcTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.data = json.loads(f.DIAGNOSTIC.read_text(encoding='utf-8'))
        cls.apps, cls.unknown = f.app_witnesses(cls.data, 'MAX')
        cls.boost = f.boost_routes(cls.data, 'MAX')

    def extract(self, name, specs, **kw):
        return f.app_witnesses(f.fixture(self.data, name, specs, **kw), 'MAX')[0]

    def chosen(self, apps, refs=None):
        return f.m.evaluate_apps(apps, self.apps if refs is None else refs, f.WEIGHTS)['rows'][0]

    def test_direct_global_can_be_primary(self):
        apps = self.extract('direct-main', f.direct() + f.rate(selection='RANDOM', quantity=1))
        row = self.chosen(apps)
        self.assertEqual(row['witness']['mode'], 'DIRECT')
        self.assertIsNone(row['witness']['rate'])
        self.assertNotIn('rate', row['effective_weights'])
        self.assertEqual(row['witness']['scope_shares'], [0, 0, 1])
        self.assertEqual(row['witness']['complements'][0]['mode'], 'RATE_BASED')

    def test_rate_global_can_be_primary(self):
        row = self.chosen(self.extract('rate-main', f.rate() + f.direct(selection='RANDOM', quantity=1)))
        self.assertEqual(row['witness']['mode'], 'RATE_BASED')
        self.assertEqual(row['witness']['attempts'], 1)
        self.assertEqual(row['witness']['rate'], 90)
        self.assertEqual(row['witness']['direct_extra'], 1)

    def test_complements_are_disjoint_and_proc_used_once(self):
        apps = self.extract('proc', f.direct() + f.rate(selection='RANDOM', quantity=1, proc=35))
        row = self.chosen(apps)['witness']
        self.assertAlmostEqual(row['complement_mass'], .35)
        self.assertEqual(len(row['skill_applications']), 2)
        self.assertEqual(set(row['portfolio_effects']), {row['applications'][0]['effect']})
        self.assertNotEqual(row['skill_applications'][0]['provenance']['effect_id'],
                            row['skill_applications'][1]['provenance']['effect_id'])
        self.assertEqual(row['skill_applications'][1]['availability']['chance'], 35)

    def test_addition_cannot_reduce_either_mechanism_fixed_reference(self):
        for principal in (f.rate(2, 100), f.direct(2)):
            old = self.extract('monotone', principal)
            added = principal + f.direct(selection='RANDOM', quantity=1, persistent=False, proc=35) + f.rate(1, 50, persistent=False)
            new = self.extract('monotone', added)
            self.assertGreaterEqual(self.chosen(new)['score'] + f.m.EPS, self.chosen(old)['score'])
            self.assertEqual(len(self.chosen(new)['witness']['skill_applications']), 4)

    def test_all_nine_or_pairs_remain_whole(self):
        groups = {}
        for c in self.data['candidates']:
            if c['stage'] != 'MAX': continue
            for a in c['contexts'][0]['application']['applications']:
                choice = a['attempt'].get('choice')
                if choice:
                    groups.setdefault(choice['group_id'], set()).add(a['atom']['provenance']['effect_id'])
        self.assertEqual(len(groups), 9)
        self.assertTrue(all(len(ids) == 2 for ids in groups.values()))
        for w in self.apps:
            focus = set(w['portfolio_effects'])
            for ids in groups.values():
                if focus & ids: self.assertEqual(focus & ids, ids)
            for a in w['applications']:
                if a['weight'] < 1: self.assertEqual(a['weight'], .5)
        baryon = [w for w in self.apps if w['name'] == 'Baryon Naruto']
        self.assertEqual(max(w['attempts'] for w in baryon), 2)
        kuro = [w for w in self.apps if w['name'] == 'Kurotsuchi']
        self.assertEqual(max(w['attempts'] for w in kuro), 2)

    def test_no_cross_skill_variant_combination(self):
        hades = [w for w in self.apps if w['name'] == 'Hades']
        self.assertEqual({w['variant'] for w in hades}, {'NORMAL', 'SPECIAL'})
        self.assertTrue(all(w['attempts'] == 1 for w in hades))

    def test_unknown_and_mixed_or_keep_uncertainty(self):
        d = copy.deepcopy(self.data)
        d['candidates'] = [next(c for c in d['candidates'] if c['stage'] == 'MAX' and c['entity']['name'] == 'Baryon Naruto')]
        d['candidates'][0]['contexts'] = d['candidates'][0]['contexts'][:1]
        d['candidates'][0]['contexts'][0]['application']['applications'][1]['attempt']['application'] = dict(type='DIRECT')
        apps, unknown = f.app_witnesses(d, 'MAX')
        self.assertFalse(apps)
        self.assertEqual(len(unknown), 1)
        self.assertEqual(len(unknown[0]['skill_applications']), 3)
        self.assertFalse(self.unknown)

    def test_unknown_proc_scope_is_not_imputed(self):
        d = f.fixture(self.data, 'unknown-proc', f.direct(proc=35))
        a = d['candidates'][0]['contexts'][0]['application']['applications'][0]
        a['atom']['availability']['chance_scope'] = 'UNKNOWN'
        apps, unknown = f.app_witnesses(d, 'MAX')
        self.assertFalse(apps)
        self.assertEqual(len(unknown), 1)
        self.assertEqual(unknown[0]['skill_applications'][0]['availability']['chance_scope'], 'UNKNOWN')

    def test_balanced_exceptional_is_reachable(self):
        added = self.extract('balanced', f.rate(4, 130), growth=90, speed=180)
        pool = self.apps + added
        row = next(r for r in f.m.evaluate_apps(pool, pool, f.WEIGHTS)['rows'] if r['witness']['id'] == 'synthetic:balanced')
        self.assertEqual(row['classification']['band'], 'Exceptional')
        self.assertTrue(row['classification']['robust'])
        self.assertGreaterEqual(row['leave_one_block_out_min_percentile'], .80)
        self.assertGreater(row['classification']['tail_percentile'], .93)
        self.assertEqual(len(row['witness']['skill_applications']), 4)

    def test_unbalanced_extreme_never_exceptional(self):
        added = self.extract('isolated', f.rate(1, 10000, selection='RANDOM', quantity=1, persistent=False))
        pool = self.apps + added
        row = next(r for r in f.m.evaluate_apps(pool, pool, f.WEIGHTS)['rows'] if r['witness']['id'] == 'synthetic:isolated')
        self.assertNotIn(row['classification']['band'], ['Very High', 'Exceptional'])

    def test_ties_small_and_negligible_dispersion(self):
        self.assertEqual(f.classified(50, [50] * 30)['band'], 'Moderate')
        self.assertEqual(f.classified(100, [20, 30, 100])['band'], 'Unbanded')
        values = [60 + i * .00001 for i in range(30)]
        self.assertEqual({f.classified(x, values)['band'] for x in values}, {'Moderate'})
        self.assertNotEqual(f.classified(60.001, values + [60.001])['band'], 'Exceptional')

    def test_boost_cohorts_and_nature_preparability(self):
        self.assertEqual(len(self.boost['available']), 25)
        self.assertEqual(len(self.boost['potential']), 9)
        last = next(x for x in self.boost['available'] if x['name'] == 'Hinata the Last')
        self.assertEqual(last['magnitude'], 30)
        self.assertEqual(last['eligible_fraction'], 1)
        self.assertTrue(last['certifies_available_minimum'])
        self.assertEqual(last['targets'][0]['natures'], ['FIRE', 'WATER', 'WIND'])
        soccer = next(x for x in self.boost['potential'] if x['name'] == 'Hinata (Soccer Star)')
        self.assertEqual(soccer['magnitude'], 5)
        self.assertEqual(soccer['targets'][0]['selection'], 'HIGHEST')
        self.assertEqual(soccer['targets'][0]['ranking_key'], 'stat:control_resistance')
        self.assertEqual(soccer['enemy_scope'], 0)
        jigen = next(x for x in self.boost['potential'] if x['name'] == 'Otsutsuki Jigen')
        self.assertEqual(jigen['availability'], 0)
        self.assertEqual(jigen['evidence'][0]['atom']['availability']['trigger'], 'ON_NORMAL_ATTACK')
        self.assertEqual(jigen['targets'][0]['roles'], ['ASSAULTER'])

    def test_potential_never_certifies_minimum_or_changes_available_references(self):
        old = f.evaluate_boost(self.boost, self.boost)
        altered = copy.deepcopy(self.boost)
        extreme = copy.deepcopy(altered['potential'][0])
        extreme.update(id='synthetic:5000', name='SYNTH 5000', magnitude=5000., enemy_scope=0)
        altered['potential'].append(extreme)
        new = f.evaluate_boost(altered, altered)
        self.assertEqual(old['available'], new['available'])
        for row in new['potential']['rows']:
            self.assertFalse(f.satisfies_boost_minimum(row, 'Minor'))
        last = next(r for r in new['available']['rows'] if r['witness']['name'] == 'Hinata the Last')
        self.assertTrue(f.satisfies_boost_minimum(last, 'High'))

    def test_uniform_tiny_rate_perturbation_has_no_band_jumps(self):
        old = f.m.evaluate_apps(self.apps, self.apps, f.WEIGHTS)
        changed = copy.deepcopy(self.apps)
        for w in changed:
            if w['rate'] is not None: w['rate'] += .001
        new = f.m.evaluate_apps(changed, changed, f.WEIGHTS)
        self.assertTrue(all(x['old_band'] == x['new_band'] for x in f.compare(old, new)))

    def test_smoothing_preserves_ties_scaling_and_tiny_numeric_changes(self):
        values = [90.] * 20 + [95.] * 10 + [100.] * 5 + [115.] * 4
        self.assertAlmostEqual(f.norm(90, values), f.norm(900, [x*10 for x in values]))
        self.assertLess(abs(f.norm(90.001, values) - f.norm(90, values)), .0001)
        self.assertGreater(f.norm(95, values), f.norm(90, values))
        self.assertEqual(f.norm(90, [90]*30), .5)
        self.assertEqual(f.norm(2, [0, 1, 2], True), f.legacy.norm(2, [0, 1, 2], True))

    def test_single_tie_break_is_not_a_score_jump(self):
        old = f.m.evaluate_apps(self.apps, self.apps, f.WEIGHTS)
        changed = copy.deepcopy(self.apps)
        for w in changed:
            if w['name'] == 'Indra&Ashura' and w['rate'] is not None: w['rate'] += .001
        new = f.m.evaluate_apps(changed, changed, f.WEIGHTS)
        for row in f.compare(old, new):
            self.assertEqual(row['old_band'], row['new_band'])
            self.assertLess(abs(row['new_score'] - row['old_score']), .002)


if __name__ == '__main__':
    unittest.main()
