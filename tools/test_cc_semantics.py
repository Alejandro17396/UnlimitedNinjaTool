"""Approved clause-level CC acceptance cases; importer inputs never use this fixture."""
import collections
import copy
import json
import unittest
from pathlib import Path

import cc_catalogue
import cc_semantics as cc

ROOT = Path(__file__).resolve().parents[1]
PACKAGE = ROOT/'data/intake/package'


def expected_target(label):
    target = {'side': 'ENEMY', 'selection': 'ALL'}
    if label.startswith('R1') or label == 'R2':
        target.update(selection='RANDOM', quantity=2 if label == 'R2' else 1)
    elif label.startswith('HP_'):
        target.update(selection='HIGHEST' if label == 'HP_MAX1' else 'LOWEST', quantity=1, ranking_key='CURRENT_HP')
    elif label in ('VANGUARD', 'ASSAULTER', 'SUPPORTER'):
        target['roles'] = ['SUPPORT' if label == 'SUPPORTER' else label]
    elif label in ('MALE', 'FEMALE'):
        target['genders'] = [label]
    elif label != 'ALL':
        target['natures'] = label.split('+')
    return target


def canonical_target(target):
    return json.dumps({k: sorted(v) if isinstance(v, list) else v for k, v in target.items()}, sort_keys=True)


class CcAcceptance(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.docs = [cc.read(p) for p in sorted((PACKAGE/'content').glob('ninja*.json'))]
        cls.stats = cc.read(ROOT/'data/reference/stats.json')
        cls.inventory = cc.inventory(cls.docs, cls.stats)
        cls.expected = cc.read(ROOT/'tools/fixtures/cc-audited-applications.json')['applications']

    def records(self, name):
        return [a for a in self.inventory['records'] if a['ninja'] == name]

    def test_complete_census(self):
        for key, value in {'ninjas':81,'source_skills':89,'skills_with_cc':51,'applications':93,
                           'choice_groups':9,'cc_identities':18,'legacy_normal_attacks':1}.items():
            self.assertEqual(self.inventory[key], value)
        self.assertEqual(self.inventory['modes'], {'RATE_BASED':72,'DIRECT':21})
        self.assertEqual(len({r['effect_id'] for r in self.inventory['records']}),93)
        self.assertEqual(collections.Counter(a['removal_policy'] for a in self.inventory['records']),
                         {'UNCLEANSABLE':69,'CLEANSABLE':24})

    def test_all_93_occurrences_match_approved_semantics(self):
        actual = collections.Counter((a['ninja_id'],a['skill_id'],a['status_id'],a['application']['type'],
            a['application'].get('base_points'),a['duration_rounds'],canonical_target(a['target']),a['proc'])
            for a in self.inventory['records'])
        expected = collections.Counter((a['ninja_id'],a['skill_id'],a['status_id'],a['mode'],
            a.get('base_points'),a['duration_rounds'],canonical_target(expected_target(a['target'])),a['proc'])
            for a in self.expected)
        self.assertEqual(actual, expected)

    def test_representative_contract_before_broad_migration(self):
        shika = self.records('Shikamaru Nara')
        self.assertEqual({a['status_id'] for a in shika}, {'status:wind_bound','status:curse_fixation'})
        self.assertTrue(all(a['application']['base_points']==90 and not a.get('choice') for a in shika))
        self.assertTrue(all(a['target']['selection']=='ALL' and a['variant']=='SPECIAL' for a in shika))
        baryon = self.records('Baryon Naruto')
        self.assertEqual(len(baryon),3)
        self.assertEqual(sum('choice' in a for a in baryon),2)
        self.assertEqual(len(self.records('Kamado Nezuko')),3)
        terumi = self.records('Terumi Mei')
        self.assertTrue(all(a['target']['selection']=='ALL' for a in terumi if a['status_id']!='status:charm'))
        hotaru = self.records('Hotaru')
        self.assertEqual(len(hotaru),2)
        self.assertEqual([a['application'] for a in hotaru],[{'type':'DIRECT'},{'type':'DIRECT'}])
        self.assertEqual([a['proc'] for a in hotaru],[None,35])
        self.assertEqual(hotaru[1]['proc_scope'],'PER_ACTIVATION')
        self.assertEqual(hotaru[1]['target_context'],{'exclude_selected_by':hotaru[0]['effect_id']})
        self.assertTrue(all(a['target']==expected_target('R1') and a['variant']=='NORMAL' for a in hotaru))
        self.assertTrue(all(a['source_properties']==[{'stat_id':'stat:final_damage','value':160},
                                                   {'stat_id':'stat:damage_rate','value':160}] for a in hotaru))

    def test_or_groups_independent_and_exception_preserved(self):
        groups = [g for d in self.docs for s in d['skills'] for g in s.get('cc_choice_groups',[])]
        self.assertEqual(len(groups),9)
        self.assertTrue(all(g['scope']=='PER_ACTIVATION' and g['relation']=='INDEPENDENT'
                            and [a['weight'] for a in g['alternatives']]==[50,50] for g in groups))
        self.assertEqual(sum(bool(a.get('choice')) for a in self.inventory['records']),18)
        self.assertEqual(len({a['choice']['group_id'] for a in self.records('Kurotsuchi')}),2)
        self.assertTrue(all(not a.get('choice') for a in self.records('Orochimaru from Boruto')))

    def test_variant_and_hp_uncertainty_are_nominal(self):
        self.assertTrue(all(a['variant']=='NORMAL' for a in self.records('4-Tail Roshi')))
        self.assertEqual([a['variant'] for a in self.records('Hades')],['NORMAL','SPECIAL'])
        self.assertEqual([a['variant'] for a in self.records('Uzumaki Kushina (Summer)')],['NORMAL','SPECIAL'])
        self.assertTrue(all(a['variant']=='PUBLISHED_UNSPECIFIED' for a in self.records('Daiguren Toshiro')))
        ranked = [a for a in self.inventory['records'] if a['target'].get('ranking_key')=='CURRENT_HP']
        self.assertEqual(len(ranked),6)
        self.assertTrue(all(a['target_context']=={'selection_timing':'AFTER_SKILL_DAMAGE','tie_policy':'UNKNOWN'} for a in ranked))
        self.assertTrue(all(a['stage_origin']=='BASE' for a in self.inventory['records']))

    def test_migration_is_idempotent_and_preserves_non_cc_and_originals(self):
        for original in self.docs:
            doc = copy.deepcopy(original)
            path = PACKAGE/'evidence/ninjas'/(doc['id'].replace(':','_')+'.json')
            manifest = cc.read(path) if path.exists() else {}
            cc.migrate_ninja(doc,manifest,self.stats,'evidence/ninjas/'+path.name)
            self.assertEqual(doc,original,original['name'])

    def test_help_projection_has_one_mechanical_authority(self):
        projection = cc_catalogue.project(self.stats, cc.read(ROOT/'frontend/src/status-help/catalogue.json'),
                                          cc.read(ROOT/'data/reference/cc-help-bindings.json'))
        self.assertEqual(len(projection),18)
        self.assertEqual(projection,cc.read(ROOT/'frontend/src/status-help/cc-mechanics.json'))

    def test_runtime_seed_reuses_generated_cc_without_a_generation_cycle(self):
        runtime = cc.read(ROOT/'data/catalogue.json')['content_files']
        generated = 'data/intake/package/content/ninja_kamado_nezuko.json'
        authored = 'data/examples/ninjas/kamado_nezuko.json'
        self.assertIn(generated, runtime)
        inputs = cc_catalogue.authored_seed_files()
        self.assertIn(authored, inputs)
        self.assertTrue(all(not p.startswith('data/intake/package/') for p in inputs))
        self.assertEqual(cc.read(ROOT/generated)['id'],cc.read(ROOT/authored)['id'])

    def test_ambiguous_future_wording_remains_unknown_and_legacy_is_retained(self):
        skill = {'id':'skill:test','name':'Unspecified','original_text':{'text':'May apply Charm to enemies for 2 rounds.'},'effects':[]}
        cc.migrate_skill('ninja:test',skill,{},self.stats,'evidence/test.json')
        self.assertEqual(skill['effects'][0]['cc_attempt']['application']['type'],'UNKNOWN')
        legacy = {'id':'skill:old','name':'Old','original_text':{'text':''},'effects':[{
            'id':'effect:old','actions':[{'type':'APPLY_STATUS','status_id':'status:seal','duration_rounds':2}]}]}
        before = copy.deepcopy(legacy)
        cc.migrate_skill('ninja:old',legacy,{},self.stats,'evidence/old.json')
        self.assertEqual(legacy,before)


if __name__ == '__main__':
    unittest.main()
