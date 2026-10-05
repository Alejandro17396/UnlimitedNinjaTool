"""Game-text examples verified in the regenerated catalogue, independent of parser internals."""
import json
import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]/'data/intake/package'


class CatalogueRegressions(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        docs = [json.loads(p.read_text(encoding='utf8')) for p in (ROOT/'content').glob('*.json')]
        cls.ninjas = {d['name']:d for d in docs if d['kind']=='ninja_definition'}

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


if __name__ == '__main__': unittest.main()
