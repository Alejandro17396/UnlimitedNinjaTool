"""Game-text examples verified in the regenerated catalogue, independent of parser internals."""
import json
import re
import unittest
from pathlib import Path
from copy import deepcopy
from ninja_semantics import interpret_opening_attributes

ROOT = Path(__file__).resolve().parents[1]/'data/intake/package'


class CatalogueRegressions(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        docs = [json.loads(p.read_text(encoding='utf8')) for p in (ROOT/'content').glob('*.json')]
        cls.ninjas = {d['name']:d for d in docs if d['kind']=='ninja_definition'}

    def test_base_talent_opening_groups_in_both_packages(self):
        latest = ROOT.parent/'2026-11-13-update/package/content'
        counts = [0, 0]
        documentary_groups = 0
        for p in latest.glob('ninja*.json'):
            ninja = json.loads(p.read_text(encoding='utf8'))
            talent = ninja['talent']
            if ninja['name'] in self.ninjas:
                self.assertEqual(talent, self.ninjas[ninja['name']]['talent'])
            normalized = deepcopy(talent)
            interpret_opening_attributes(normalized)
            self.assertEqual(normalized, talent, ninja['name'])
            opening = next(l for l in talent['original_text']['text'].splitlines() if l.startswith('Increases self '))
            group = re.split(r'\s*\(\d|\s+by |,\s*\d+%', opening, maxsplit=1)[0]
            if not re.search(r'\bhp\b',group,re.I):
                continue
            attributes = re.findall(r'\b(agility|force|chakra|hp)\b',group,re.I)
            canonical = ['Power' if name.lower() == 'hp' else name.title() for name in attributes]
            records = json.loads(talent.get('documented_mechanics_json', '[]'))
            if isinstance(records, list):
                for record in records:
                    if record.get('raw_English', '').strip() == opening:
                        modifier = record['normalized_mechanics'][0]['modifiers'][0]
                        self.assertEqual(modifier['concepts'], canonical, ninja['name'])
                        self.assertEqual(modifier['source_percent'], 60 if '(60%)' in opening else None)
                        self.assertTrue(any(term.get('current_application_identity') == 'stat:power'
                                            for term in record['recognized_terms']))
                        documentary_groups += 1
            own = [a for e in talent['effects'] if e['target']['side']=='SELF' and e['trigger']=='ALWAYS'
                   for a in e['actions']]
            power = [a['value'] for a in own if a.get('stat_id')=='stat:power']
            if '(60%)' in opening or 'by 60%' in opening:
                counts[0] += 1
                self.assertEqual(power,[60],ninja['name'])
                self.assertFalse(any(a.get('stat_id')=='stat:hp' and a['value']==60 for a in own),ninja['name'])
            else:
                counts[1] += 1
                self.assertEqual(power,[],ninja['name'])
                expected = re.findall(r'\b(agility|force|chakra|hp)\b',group,re.I)
                self.assertEqual(talent['unquantified_self_attributes'],
                                 ['stat:'+('power' if a.lower()=='hp' else a.lower()) for a in expected])
        self.assertEqual(counts,[62,12])
        self.assertEqual(documentary_groups, 30)
        self.has('Hashirama-Madara','stat:hp',80,'SELF')
        for stat in ('stat:physical_defense','stat:strategy_defense'):
            self.has('Hashirama-Madara',stat,80,'SELF')
        self.has('Hashirama-Madara','stat:hp',35,'ALLY')
        self.has('Kashin Koji','stat:hp',150,'SELF')
        hidan = json.loads((latest/'ninja_source_1560725954488172585.json').read_text(encoding='utf8'))
        own = [(a.get('stat_id'),a.get('value')) for e in hidan['talent']['effects']
               if e['target']['side']=='SELF' and e['trigger']=='ALWAYS' for a in e['actions']]
        self.assertEqual(own.count(('stat:hp',50)),1)
        self.assertEqual(own.count(('stat:block_rate',60)),1)

    def has(self, name, stat, value, side, natures=(), roles=()):
        rows = self.ninjas[name]['talent']['effects']
        self.assertTrue(any(e['target']['side']==side and set(e['target'].get('natures',[]))==set(natures)
                            and set(e['target'].get('roles',[]))==set(roles)
                            and any(a.get('stat_id')==stat and a.get('value')==value for a in e['actions'])
                            for e in rows), (name,stat,value,side,natures,roles))

    def test_reviewed_examples_preserve_stats_values_and_selectors(self):
        self.assertEqual(len(self.ninjas),81)
        self.has('Hashirama-Madara','stat:control_resistance',25,'ALLY',['WATER','FIRE','EARTH'])
        self.has('Hashirama-Madara','stat:avoid_injury',40,'ALLY',['WATER','FIRE','EARTH'])
        self.has('Hashirama-Madara','stat:attack',30,'ALLY',['WATER','FIRE','EARTH'])
        self.has('Summer Pain','stat:control_resistance',25,'ALLY',['WATER','FIRE','THUNDER'])
        self.has('Summer Pain','stat:physical_defense',50,'ALLY',['WATER','FIRE','THUNDER'])
        self.has('Xmas Temari','stat:control_resistance',25,'ALLY',['EARTH','FIRE','THUNDER'])
        self.has('Susano Itachi&Sasuke','stat:control_resistance',30,'SELF')
        self.has('Uchiha Hikari','stat:control_resistance',25,'ALLY',['WATER','EARTH','THUNDER'])
        self.has('Hyakki Sasori','stat:control_resistance',-20,'ENEMY',['NONE'])
        self.has('Urashiki Ōtsutsuki','stat:speed',-5,'ENEMY',['NONE','EARTH'])
        self.has('Kashin Koji','stat:crit_damage_resistance',50,'SELF')
        self.has('6th Mizukage Chojuro','stat:healing_rate',40,'ALLY',['WATER'])
        self.has('6th Mizukage Chojuro','stat:physical_defense_shield',70,'ALLY')
        self.has('Hokage Candidate Danzo','stat:attack',-40,'ENEMY',roles=['SUPPORT'])
        self.has('Uzumaki Boruto','stat:physical_defense',40,'ALLY',['WATER'])
        self.has('Uzumaki Boruto','stat:final_damage_reduction',20,'ALLY',['FIRE'])

    def test_no_nature_descriptor_becomes_chakra_and_real_attribute_stays(self):
        for ninja in self.ninjas.values():
            effects = list(ninja['talent']['effects'])
            for awakening in ninja['talent_awakenings']:
                for operation in awakening['operations']: effects.extend(operation.get('effects',[]))
            for e in effects:
                if re.search(r'\bchakra(?: nature)? allies\b',e.get('source_text',''),re.I):
                    self.assertFalse(any(a.get('stat_id')=='stat:chakra' for a in e['actions']),ninja['name'])
        self.has('Hyakki Sasori','stat:chakra',60,'SELF')

    def test_dot_metadata_is_not_parsed_as_a_power_buff(self):
        for name,side,natures,roles,value,types in [('Hyakki Sasori','ENEMY',['FIRE'],[],-30,12),('6th Mizukage Chojuro','ALLY',[],['VANGUARD'],30,9)]:
            self.has(name,'stat:dot_damage',value,side,natures,roles)
            relevant = [e for e in self.ninjas[name]['talent']['effects'] if any(a.get('stat_id')=='stat:dot_damage' for a in e['actions'])]
            for e in relevant:
                self.assertFalse(any(a.get('stat_id')=='stat:power' for a in e['actions']))
                for a in e['actions']:
                    if a.get('stat_id')=='stat:dot_damage': self.assertEqual(len(a['dot_types']),types)

    def awakening(self, name, stage='AW1'):
        return [e for a in self.ninjas[name]['talent_awakenings'] if a['stage']==stage
                for o in a['operations'] for e in o.get('effects',[])]

    def test_static_clauses_found_by_the_strategic_profiles_analysis(self):
        for stat,value in [('stat:speed',116),('stat:hp',30),('stat:avoid_injury',40),('stat:physical_defense',40),('stat:strategy_defense',40)]:
            self.has('Kurotsuchi',stat,value,'ALLY')
        self.has('Urashiki Ōtsutsuki','stat:speed',112,'ALLY')
        self.has('Urashiki Ōtsutsuki','stat:damage_rate',30,'ALLY')
        for stat in ('stat:hp','stat:physical_defense','stat:strategy_defense'):
            self.has('Uzumaki Menma',stat,30,'SELF')
        self.assertFalse(any(e['target']['side']=='ALLY' and 'Born with' in e['source_text'] for e in self.ninjas['Uzumaki Menma']['talent']['effects']))
        for name,stat,value in [('Hiruko Sasori','stat:crit_rate',30),('Hokage Candidate Danzo','stat:crit_rate',40),('Sai (Errant Knight)','stat:block_rate',50)]:
            self.has(name,stat,value,'SELF')
            born=[a for e in self.ninjas[name]['talent']['effects'] if e['source_text'].startswith('Born with') for a in e['actions']]
            self.assertEqual([(a['stat_id'],a['cap_policy']) for a in born],[(stat,'CAN_EXCEED_CAP')])
        (pain,)=self.awakening('Human Path Pain')
        self.assertEqual(pain['target'],{'side':'ALLY','selection':'ALL','include_self':True})
        self.assertEqual([(a['stat_id'],a['value']) for a in pain['actions']],[('stat:ignore_defense',40)])
        for name in ('7-tail Fuu','Hayate&Yugao'):
            (effect,)=self.awakening(name)
            self.assertEqual(effect['target'],{'side':'SELF','selection':'ALL'})
            self.assertEqual([(a['stat_id'],a['value']) for a in effect['actions']],[('stat:defense_shield_resistance',25)])

    def test_scopes_that_are_not_the_team(self):
        (sarada,)=self.awakening('Uchiha Sarada')
        self.assertTrue(sarada['target']['is_main_character'])
        oro=self.ninjas['Orochimaru (Akatsuki)']
        ranked=[e for e in oro['talent']['effects'] if e['target']['selection']!='ALL']
        self.assertEqual(len(ranked),1)
        self.assertEqual(ranked[0]['target'],{'side':'ALLY','selection':'LOWEST','include_self':True,'quantity':1,'ranking_key':'CURRENT_HP'})
        self.assertEqual([(a['stat_id'],a['value']) for a in ranked[0]['actions']],[('stat:avoid_injury',50)])
        self.assertNotIn('editorial_notes',oro)
        (jigen,)=self.awakening('Otsutsuki Jigen')
        self.assertEqual(jigen['target'].get('character_group_ids'),['group:ninja:hashirama_madara'])
        self.assertNotIn('character_ids',jigen['target'])
        self.assertIn('group:ninja:hashirama_madara',self.ninjas['Hashirama-Madara']['character_group_ids'])


if __name__ == '__main__': unittest.main()
