"""Tests of the isolated experiment; no production evaluator changes."""
import copy
import importlib.util
import json
from pathlib import Path
import unittest

ROOT=Path(__file__).resolve().parents[1]
spec=importlib.util.spec_from_file_location('cc_adaptive',ROOT/'tools/analyse-mechanical-cc-adaptive.py')
m=importlib.util.module_from_spec(spec)
spec.loader.exec_module(m)


class AdaptiveCcTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.data=json.loads((ROOT/'target/mechanical-cc-calibration-validated-20261009/mechanical-cc-diagnostic.json').read_text())
        cls.apps=m.app_witnesses(cls.data,'MAX')
        cls.boost=m.boosts(cls.data,'MAX')
        cls.template=next(w for w in cls.apps if w['name']=='Shikamaru Nara')

    def rows(self,name):return [w for w in self.apps if w['name']==name]

    def test_real_coverage_and_own_rates(self):
        self.assertEqual(len({w['id'] for w in self.apps}),47)
        self.assertEqual(len(m.references(self.apps)['rate']),39)
        for name,rate in [('Shikamaru Nara',100),('Mitarashi Anko',95)]:
            self.assertEqual(max(w['attempts'] for w in self.rows(name)),2)
            self.assertTrue(all(w['rate']==rate for w in self.rows(name)))
        nezuko=self.rows('Kamado Nezuko')
        self.assertTrue(any(w['rate']==115 and w['attempts']==2 and w['direct_extra']==1 for w in nezuko))
        self.assertTrue(any(w['rate']==90 for w in nezuko))

    def test_or_is_not_simultaneous(self):
        self.assertEqual(max(w['attempts'] for w in self.rows('Baryon Naruto')),2)
        self.assertTrue(any(w['attempts']==2 and w['persistence']==.5 for w in self.rows('Kurotsuchi')))
        self.assertTrue(all(len(w['portfolio_effects']) in [2,4] for w in self.rows('Kurotsuchi')))

    def test_hotaru_single_proc_and_no_rate(self):
        for w in self.rows('Hotaru'):
            self.assertEqual(w['rate'],None)
            self.assertAlmostEqual(w['attempts'],1.35)
            self.assertEqual(w['direct_extra'],None)
            self.assertEqual([a['proc'] for a in w['applications']],[1,.35])

    def test_separate_variants_do_not_stack(self):
        hades=self.rows('Hades')
        self.assertEqual({w['variant'] for w in hades},{'NORMAL','SPECIAL'})
        self.assertTrue(all(w['attempts']==1 for w in hades))

    def test_global_coverage_does_not_make_random_attempt_global(self):
        ctx=copy.deepcopy(next(c for c in self.data['candidates'] if c['stage']=='MAX' and c['entity']['name']=='Shikamaru Nara')['contexts'][0])
        aa=copy.deepcopy(ctx['application']['applications'])
        aa[1]['target'].update(selection='RANDOM',quantity=1)
        floor=m.global_floor_witness(dict(id='test',name='test'),'MAX',ctx,('test','SPECIAL'),aa)
        self.assertEqual(floor['attempts'],2)
        self.assertEqual(floor['scope_shares'],[.5,0.,.5])

    def test_or_random_branch_does_not_prove_global_coverage(self):
        ctx=next(c for c in self.data['candidates'] if c['stage']=='MAX' and c['entity']['name']=='Baryon Naruto')['contexts'][0]
        aa=copy.deepcopy(ctx['application']['applications'][1:])
        aa[1]['target'].update(selection='RANDOM',quantity=1)
        self.assertFalse(m.whole_selector_union(aa))

    def test_new_cleanable_attempt_does_not_dilute_existing_capacity(self):
        c=copy.deepcopy(next(c for c in self.data['candidates'] if c['stage']=='MAX' and c['entity']['name']=='Shikamaru Nara'))
        c['contexts']=[c['contexts'][0]]
        before=m.app_witnesses(dict(candidates=[c]),'MAX')
        a=copy.deepcopy(c['contexts'][0]['application']['applications'][0])
        a['removal_policy']='CLEANSABLE';a['status_name']='TEST cleanable'
        a['atom']['provenance']['effect_id']='synthetic:additional-cleanable'
        c['contexts'][0]['application']['applications'].append(a)
        c['contexts'][0]['own_rates'].append(dict(effect_id='synthetic:additional-cleanable',action_index=0,nominal_points=90.))
        after=m.app_witnesses(dict(candidates=[c]),'MAX')
        old=m.evaluate_apps(before,self.apps,m.SCENARIOS['B_breadth'])['rows'][0]
        new=m.evaluate_apps(after,self.apps,m.SCENARIOS['B_breadth'])['rows'][0]
        self.assertGreaterEqual(new['score'],old['score'])
        self.assertEqual(len(new['witness']['skill_applications']),3)

    def test_global_selector_floor_not_incompatible_rate_maximum(self):
        pain=[w for w in self.rows('Pain Animal Path') if w.get('aggregation')=='GLOBAL_SELECTOR_FLOOR']
        self.assertTrue(pain)
        self.assertTrue(all(w['attempts']==1 and w['rate'] is None for w in pain))
        naruko=[w for w in self.rows('Uzumaki Naruko') if w.get('aggregation')=='GLOBAL_SELECTOR_FLOOR']
        self.assertFalse(naruko)  # unknown opponent gender cannot be filled in
        self.assertTrue(any(w['rate']==110 and w['conditional'] for w in self.rows('Uzumaki Naruko')))
        ctx=next(c for c in self.data['candidates'] if c['stage']=='MAX' and c['entity']['name']=='Shikamaru Nara')['contexts'][0]
        ctx=copy.deepcopy(ctx);aa=[];rr=[]
        for i,nature in enumerate(['NONE','FIRE','WATER','WIND','EARTH','THUNDER']):
            a=copy.deepcopy(ctx['application']['applications'][0]);a['target']['natures']=[nature]
            a['atom']['provenance']['effect_id']='test:'+nature
            aa.append(a);rr.append(dict(effect_id='test:'+nature,action_index=0,nominal_points=110 if i==1 else 90))
        ctx['own_rates']=rr
        floor=m.global_floor_witness(dict(id='test',name='test'),'MAX',ctx,('test','SPECIAL'),aa)
        self.assertEqual(floor['rate'],90);self.assertEqual(floor['attempts'],1)

    def test_unknown_or_mixed_modes_are_not_imputed(self):
        ctx=next(c for c in self.data['candidates'] if c['stage']=='MAX' and c['entity']['name']=='Baryon Naruto')['contexts'][0]
        aa=copy.deepcopy(ctx['application']['applications'])
        aa[1]['attempt']['application']={'type':'DIRECT'}
        with self.assertRaises(ValueError):m.make_witness({'id':'test','name':'test'},'MAX',ctx,('skill','SPECIAL'),aa,{})
        aa=copy.deepcopy(ctx['application']['applications']);aa[0]['attempt']['application']={'type':'UNKNOWN'}
        with self.assertRaises(AssertionError):m.make_witness({'id':'test','name':'test'},'MAX',ctx,('skill','SPECIAL'),aa,{})

    def test_ties_and_scaling(self):
        values=[10.,20.,20.,30.]
        self.assertEqual(m.norm(20.,values),m.norm(20.,values))
        self.assertAlmostEqual(m.norm(20.,values),m.norm(200.,[v*10 for v in values]))
        self.assertEqual(m.midrank(20.,values),.5)

    def test_flat_and_small_pools(self):
        self.assertEqual(m.classified(50,[50]*30)['band'],'Moderate')
        self.assertEqual(m.classified(50,[40,50,60])['band'],'Unbanded')
        self.assertFalse(m.classified(100,[50]*30+[100])['robust'])

    def test_low_dispersion_not_artificial_bands(self):
        pool=[m.synthetic_app(self.template,f'tiny-{i}',2,90+i*.0001) for i in range(30)]
        e=m.evaluate_apps(pool,pool,m.SCENARIOS['A_priorities'])
        self.assertEqual({r['classification']['band'] for r in e['rows']},{'Moderate'})
        self.assertLess(max(r['score'] for r in e['rows'])-min(r['score'] for r in e['rows']),.02)

    def test_monotonic_fixed_reference_and_coherent_witness(self):
        refs=m.references(self.apps);w=copy.deepcopy(self.template)
        lower=m.weighted(m.components(w,refs)[0],m.SCENARIOS['A_priorities'],refs)[0]
        w['rate']+=20
        self.assertGreater(m.weighted(m.components(w,refs)[0],m.SCENARIOS['A_priorities'],refs)[0],lower)
        e=m.evaluate_apps(self.apps,self.apps,m.SCENARIOS['A_priorities'])
        for r in e['rows']:
            self.assertIn(r['witness'],self.apps)
            self.assertAlmostEqual(sum(r['contributions'].values()),r['score'])
            self.assertGreaterEqual(r['score'],0);self.assertLessEqual(r['score'],100)

    def test_assaulter_is_evaluable(self):
        self.assertTrue(self.rows('Daiguren Toshiro'))
        self.assertTrue(all(w['role']=='ASSAULTER' and w['rate']==95 for w in self.rows('Daiguren Toshiro')))

    def test_boost_real_conditions_and_hinata(self):
        self.assertEqual(len(self.boost),34)
        self.assertEqual(sum(not w['conditional'] for w in self.boost),25)
        soccer=next(w for w in self.boost if w['name']=='Hinata (Soccer Star)')
        self.assertEqual(soccer['magnitude'],5)
        self.assertEqual(soccer['ready_points'],0)
        self.assertEqual(soccer['enemy_scope'],0)
        self.assertTrue(soccer['conditional'])
        self.assertNotIn('Shikamaru Nara',{w['name'] for w in self.boost})

    def test_evolution_and_isolated_extremes(self):
        experiments,_=m.experiments(self.apps,self.boost)
        for e in experiments:
            if e['name'].startswith('isolated_') and e['profile']=='APPLICATION':
                new=[r for r in e['changes'] if r['old_score'] is None]
                self.assertTrue(all(r['new_band'] not in ['Very High','Exceptional'] for r in new))
        e=next(e for e in experiments if e['name']=='many_boost40_ties')
        self.assertTrue(any(r['old_band']!=r['new_band'] for r in e['changes'] if r['old_score'] is not None))
        new=[r for r in e['changes'] if r['old_score'] is None]
        self.assertEqual(len({r['new_score'] for r in new}),1)


if __name__=='__main__':unittest.main()
