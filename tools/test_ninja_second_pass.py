"""Acceptance of the reviewed 50 against actual generated definitions, not parser helpers."""
import unittest
from pathlib import Path
import audit_ninja_semantics as audit
from audit_ninja_second_pass import EXPECT, verify_target
import ninja_selectors

ROOT=Path(__file__).resolve().parents[1]


class SecondPassAcceptance(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.docs=audit.documents(ROOT/'data/intake/package')

    def test_all_49_unambiguous_fragment_actions_exist(self):
        originals=audit.read(ROOT/'docs/reports/2026-10-05-correccion-semantica-ninjas.json')['pending']
        self.assertEqual(len(originals),50)
        self.assertEqual(len(EXPECT),49)
        for index,expected in EXPECT.items():
            item=originals[index-1]
            rows=[r for r in audit.effects(self.docs[item['id']]) if r['source_text']==item['source_text']]
            for stat,value in expected:
                stat=stat if stat.startswith('mechanic:') else 'stat:'+stat
                self.assertTrue(any(r['action'].get('stat_id',r['action'].get('mechanic_id'))==stat and r['action'].get('value')==value for r in rows),(index,stat,value))
                for row in rows:
                    if row['action'].get('stat_id',row['action'].get('mechanic_id'))==stat and row['action'].get('value')==value:
                        verify_target(index,row['target'])

    def test_curated_membership_is_exact_and_pending_lists_are_empty(self):
        data=ninja_selectors.load();groups={g['id']:g for g in data['groups']}
        jinchuriki=groups['group:ninja:jinchuriki_legacy']['members']
        self.assertEqual({self.docs[i]['name'] for i in jinchuriki},{'1-Tail Gaara','4-Tail Roshi','5-tail Han','Utakata','Kyūbi Minato'})
        for ident in ('naruto','kushina','seventh_hokage_final_sasuke'):
            self.assertEqual(groups['group:ninja:'+ident]['members'],[])
        for d in self.docs.values():
            if d['kind']=='ninja_definition':
                self.assertEqual(d.get('gender'),data['genders'][d['id']])
                for g in data['groups']:
                    self.assertEqual(g['id'] in d.get('character_group_ids',[]),d['id'] in g['members'])

    def test_additional_boruto_aid_event_is_structured_not_permanent(self):
        boruto=next(d for d in self.docs.values() if d.get('name')=='Uzumaki Boruto')
        events=[obj for _,obj in audit.walk(boruto) if 'actions' in obj and
                any(a.get('stat_id')=='stat:aid_rate' and a.get('value')==-90 for a in obj['actions'])]
        self.assertEqual(len(events),1)
        self.assertEqual(events[0]['trigger'],'ON_BEING_ATTACKED')
        self.assertEqual(events[0]['target']['side'],'ALLY')
        self.assertEqual(events[0]['lifetime']['type'],'UNSPECIFIED')

    def test_all_numeric_identities_registered_and_penetration_is_instant(self):
        stats=audit.read(ROOT/'data/intake/package/stats.json');ids={s['id'] for s in stats['stats']}
        hits=[]
        for d in self.docs.values():
            for _,obj in audit.walk(d):
                if 'actions' not in obj:continue
                for action in obj['actions']:
                    if 'stat_id' in action:self.assertIn(action['stat_id'],ids)
                    if action.get('damage_type')=='PIERCE':
                        hits.append(action)
                        self.assertNotEqual(obj['trigger'],'ALWAYS')
                        self.assertEqual(obj['lifetime']['type'],'INSTANT')
        self.assertGreater(len(hits),10)
        # The incomplete source is still pending instead of an invented Reflect bonus.
        pending=audit.read(ROOT/'data/intake/package/report.json')['semantic_issues']
        self.assertEqual([x['fragment'] for x in pending],['150% rate'])


if __name__=='__main__':unittest.main()
