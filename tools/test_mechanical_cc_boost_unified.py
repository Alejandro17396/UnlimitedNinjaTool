"""Unified Boost: structural target rules, dominance and one common population."""
import copy
import importlib.util
import json
from pathlib import Path
import unittest

spec=importlib.util.spec_from_file_location('boost_unified',Path(__file__).with_name('analyse-mechanical-cc-boost-unified.py'))
u=importlib.util.module_from_spec(spec);spec.loader.exec_module(u)


class UnifiedBoostTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.data=json.loads(u.f.DIAGNOSTIC.read_text(encoding='utf-8'))
        cls.inputs=u.extract(cls.data,'MAX')
        cls.result=u.evaluate(cls.inputs,cls.inputs)
        cls.template=cls.inputs[0]

    def input(self,name):return next(r for r in self.inputs if r['name']==name)
    def row(self,name):return next(r for r in self.result['rows'] if r['witness']['name']==name)

    def test_one_population_and_common_nominal_points(self):
        self.assertEqual(len(self.result['rows']),34)
        self.assertEqual(len({r['witness']['id'] for r in self.result['rows']}),34)
        self.assertEqual(self.result['reference_scores']['n'],34)
        self.assertEqual(self.result['reference_components']['magnitude']['n'],34)
        last=self.row('Hinata the Last');cho=self.row('6th Mizukage Chojuro')
        self.assertEqual(last['components']['magnitude'],cho['components']['magnitude'])
        self.assertGreater(last['score'],cho['score'])
        for r in self.result['rows']:
            self.assertAlmostEqual(sum(r['contributions'].values()),r['score'])

    def test_structural_guarantees_and_optional_vanguard(self):
        for name in ['Gekko Hayate','Cursed Tayuya','Hinata (Soccer Star)','Otsutsuki Jigen']:
            self.assertTrue(self.input(name)['target_exists'])
        self.assertFalse(self.input('Susano Itachi&Sasuke')['target_exists'])
        for name in ['6th Mizukage Chojuro','Armored Jiraiya','Hyakki Sasori','Christmas Mito']:
            self.assertFalse(self.input(name)['target_exists'])
        supporter=u.synthetic(self.template,'support',15,side='ENEMY',roles=['SUPPORT'])
        self.assertTrue(supporter['target_exists'])
        qualified=u.synthetic(self.template,'fireass',15,side='ENEMY',roles=['ASSAULTER'],natures=['FIRE'])
        self.assertFalse(qualified['target_exists'])

    def test_more_natures_is_broader_without_frequency_claim(self):
        self.assertEqual(self.input('6th Mizukage Chojuro')['predicate_breadth'],1/6)
        self.assertEqual(self.input('Christmas Mito')['predicate_breadth'],.5)
        self.assertEqual(self.input('Armored Jiraiya')['predicate_breadth'],.5)
        self.assertEqual(self.input('Gekko Hayate')['predicate_breadth'],1/3)

    def test_equivalent_mechanisms_same_magnitude_and_score_when_scope_same(self):
        ally=u.synthetic(self.template,'ally30',30)
        enemy=u.synthetic(self.template,'enemy30',30,side='ENEMY')
        pool=self.inputs+[ally,enemy]
        r=u.evaluate(pool,pool)['rows']
        a=next(x for x in r if x['witness']['id']==ally['id'])
        e=next(x for x in r if x['witness']['id']==enemy['id'])
        self.assertEqual(a['components'],e['components'])
        self.assertEqual(a['score'],e['score'])
        self.assertEqual(a['classification']['band'],e['classification']['band'])

    def test_dominance_scores_and_bands_under_evolving_pool(self):
        pairs=[]
        for points in (5,15,30,50):
            broad=u.synthetic(self.template,f'all-{points}',points,side='ENEMY')
            for i,kw in enumerate([dict(roles=['ASSAULTER']),dict(roles=['VANGUARD']),dict(natures=['FIRE']),
                                    dict(natures=['FIRE','EARTH','WIND']),dict(genders=['FEMALE']),
                                    dict(selection='HIGHEST',quantity=1)]):
                narrow=u.synthetic(self.template,f'narrow-{points}-{i}',points,side='ENEMY',**kw)
                pairs.append((broad,narrow))
        unique={r['id']:r for pair in pairs for r in pair}
        for pool in (self.inputs+list(unique.values()),list(unique.values())):
            scores={r['witness']['id']:r for r in u.evaluate(list(unique.values()),pool)['rows']}
            for broad,narrow in pairs:
                a,b=scores[broad['id']],scores[narrow['id']]
                self.assertGreaterEqual(a['score']+u.m.EPS,b['score'])
                self.assertGreaterEqual(u.m.BANDS.index(a['classification']['band']),u.m.BANDS.index(b['classification']['band']))

    def test_assault_dominates_optional_role_existence_only(self):
        a=u.synthetic(self.template,'ass',15,side='ENEMY',roles=['ASSAULTER'])
        v=u.synthetic(self.template,'vang',15,side='ENEMY',roles=['VANGUARD'])
        r={r['witness']['id']:r for r in u.evaluate([a,v],self.inputs+[a,v])['rows']}
        self.assertGreater(r[a['id']]['score'],r[v['id']]['score'])
        self.assertEqual(a['predicate_breadth'],v['predicate_breadth'])
        self.assertEqual(a['selection_extent'],v['selection_extent'])

    def test_guaranteed_enemy_minima_are_not_excluded_as_old_potential(self):
        for name in ('Gekko Hayate','Cursed Tayuya','Hinata (Soccer Star)'):
            answer=u.minimum(self.row(name),dealer=u.dealer_global())
            self.assertEqual(answer['match'],'CONFIRMED')
        for name in ('Susano Itachi&Sasuke','6th Mizukage Chojuro','Armored Jiraiya','Christmas Mito','Hyakki Sasori'):
            self.assertEqual(u.minimum(self.row(name),dealer=u.dealer_global())['match'],'CONDITIONAL')

    def test_jigen_needs_active_event_not_merely_an_assault_target(self):
        row=self.row('Otsutsuki Jigen')
        self.assertTrue(row['witness']['target_exists'])
        self.assertFalse(row['witness']['temporal_initial'])
        self.assertEqual(row['components']['availability'],0)
        self.assertEqual(u.minimum(row,dealer=u.dealer_global())['match'],'CONDITIONAL')
        effect=row['witness']['evidence'][0]['atom']['provenance']['effect_id']
        self.assertEqual(u.minimum(row,dealer=u.dealer_global(),active_effects=[effect])['match'],'CONFIRMED')

    def test_target_existence_does_not_guarantee_rate_overlap(self):
        dealer=u.dealer_global();dealer['applications'][0]['target']['roles']=['SUPPORT']
        self.assertEqual(u.minimum(self.row('Gekko Hayate'),dealer=dealer)['match'],'NO')
        self.assertEqual(u.minimum(self.row('Hinata (Soccer Star)'),dealer=dealer)['match'],'CONDITIONAL')
        dealer=u.dealer_global();dealer['applications'][0]['target'].update(selection='RANDOM',quantity=1)
        self.assertEqual(u.minimum(self.row('Gekko Hayate'),dealer=dealer)['match'],'CONDITIONAL')
        dealer=u.dealer_global();dealer['applications'][0]['target']['character_ids']=['enemy:optional']
        self.assertEqual(u.minimum(self.row('Gekko Hayate'),dealer=dealer)['match'],'CONDITIONAL')

    def test_direct_cannot_use_boost_and_ally_nature_requires_matching_build(self):
        dealer=u.dealer_global();dealer['applications'][0]['mode']='DIRECT'
        self.assertEqual(u.minimum(self.row('Hinata the Last'),dealer=dealer)['match'],'NO')
        dealer=u.dealer_global();dealer['nature']='EARTH'
        self.assertEqual(u.minimum(self.row('Hinata the Last'),dealer=dealer)['match'],'NO')
        dealer['nature']='WATER'
        self.assertEqual(u.minimum(self.row('Hinata the Last'),dealer=dealer)['match'],'CONFIRMED')
        dealer['id']=self.row('Hinata the Last')['witness']['id']
        self.assertEqual(u.minimum(self.row('Hinata the Last'),dealer=dealer)['match'],'NO')

    def test_known_enemy_context_confirms_or_rejects_optional_targets(self):
        enemies=[dict(id='e1',role='ASSAULTER',gender='FEMALE',nature='FIRE'),dict(id='e2',role='SUPPORT',gender='MALE',nature='WATER')]
        dealer=u.dealer_global()
        self.assertEqual(u.minimum(self.row('6th Mizukage Chojuro'),dealer=dealer,enemies=enemies)['match'],'CONFIRMED')
        self.assertEqual(u.minimum(self.row('Susano Itachi&Sasuke'),dealer=dealer,enemies=enemies)['match'],'NO')
        self.assertEqual(u.minimum(self.row('Hinata (Soccer Star)'),dealer=dealer,enemies=enemies[:1])['match'],'UNKNOWN')

    def test_no_high_minimum_certified_when_general_band_below_high(self):
        low=next(r for r in self.result['rows'] if r['classification']['band']=='Minor')
        self.assertEqual(u.minimum(low,'High',u.dealer_global())['match'],'NO')

    def test_incomparable_units_do_not_create_an_inflated_cohort(self):
        unknown=u.synthetic(self.template,'relative30',30)
        unknown['magnitude_unit']='UNRESOLVED_RELATIVE_PERCENT'
        after=u.evaluate(self.inputs+[unknown],self.inputs+[unknown])
        self.assertEqual(after['reference_components'],self.result['reference_components'])
        self.assertEqual(after['reference_scores'],self.result['reference_scores'])
        self.assertEqual(len(after['uncertainties']),1)
        self.assertEqual(after['uncertainties'][0]['classification']['band'],'Unbanded')
        unknown['evidence']=[dict(atom=dict(signal=dict(stat_id='stat:speed')))]
        self.assertEqual(u.annotate(unknown)['magnitude_unit'],'UNRESOLVED_STAT_MECHANISM')

    def test_shared_max_reference_and_explicit_period_reselection(self):
        base=u.evaluate(u.extract(self.data,'BASE'),self.inputs)
        self.assertEqual(base['reference_components'],self.result['reference_components'])
        self.assertEqual(base['reference_scores'],self.result['reference_scores'])
        selected=self.inputs[:17]
        full=u.evaluate(selected,self.inputs)
        period=u.evaluate(selected,selected)
        self.assertEqual(full['reference_scores']['n'],34)
        self.assertEqual(period['reference_scores']['n'],17)
        scores={r['witness']['id']:r['score'] for r in self.result['rows']}
        self.assertTrue(all(r['score']==scores[r['witness']['id']] for r in full['rows']))

    def test_one_coherent_witness_per_source_without_component_stacking(self):
        a=u.synthetic(self.template,'coherent',50,side='ENEMY',natures=['FIRE'])
        a['temporal_initial']=False
        b=u.synthetic(self.template,'coherent',10)
        pool=self.inputs+[a,b]
        result=u.evaluate([a,b],pool)
        alternatives=[u.evaluate([r],pool)['rows'][0] for r in (a,b)]
        self.assertEqual(len(result['rows']),1)
        self.assertEqual(result['reference_scores']['n'],35)
        self.assertEqual(result['rows'][0]['score'],max(r['score'] for r in alternatives))
        self.assertTrue(any(result['rows'][0]['components']==r['components'] for r in alternatives))

    def test_ties_small_and_low_dispersion(self):
        for n,expected in [(3,'Unbanded'),(30,'Moderate')]:
            pool=[u.synthetic(self.template,str(i),30) for i in range(n)]
            self.assertEqual({r['classification']['band'] for r in u.evaluate(pool,pool)['rows']},{expected})
        pool=[u.synthetic(self.template,str(i),30+i*.00001) for i in range(30)]
        self.assertEqual({r['classification']['band'] for r in u.evaluate(pool,pool)['rows']},{'Moderate'})

    def test_synthetic_additions_recalibrate_and_tiny_change_is_small(self):
        added=[u.synthetic(self.template,str(p),p) for p in (35,40,50)]
        after=u.evaluate(self.inputs+added,self.inputs+added)
        self.assertNotEqual(after['reference_components'],self.result['reference_components'])
        self.assertEqual(after['reference_scores']['n'],37)
        near=copy.deepcopy(self.inputs);next(r for r in near if r['name']=='6th Mizukage Chojuro')['magnitude']+=.001
        delta=u.compare(self.result,u.evaluate(near,near))
        self.assertTrue(all(r['old_band']==r['new_band'] for r in delta))
        median=self.result['reference_components']['magnitude']['median']
        bandwidth=u.m.NUMERIC_CONTRAST_PRIOR*median
        bound=100*u.WEIGHTS['magnitude']*.001*(.7/(2*bandwidth)+.3/median)
        self.assertLess(max(abs(r['new_score']-r['old_score']) for r in delta),bound)

    def test_tiny_new_global_boost_does_not_jump_above_a_tied_cluster(self):
        added=u.synthetic(self.template,'near30',30.001)
        pool=self.inputs+[added]
        result=u.evaluate(pool,pool)
        row=next(r for r in result['rows'] if r['witness']['id']==added['id'])
        last=next(r for r in result['rows'] if r['witness']['name']=='Hinata the Last')
        self.assertEqual(row['classification']['band'],last['classification']['band'])
        self.assertEqual(row['classification']['band'],'High')


if __name__=='__main__':unittest.main()
