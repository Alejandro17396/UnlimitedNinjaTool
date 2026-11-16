import collections
import unittest
import ninja_semantics
from intake_pipeline import Pipeline, REPO, read


class NinjaSemantics(unittest.TestCase):
    def setUp(self):
        self.p = Pipeline.__new__(Pipeline)
        self.p.stats = read(REPO / 'data/reference/stats.json')
        self.p.effect_occurrences = collections.Counter()

    def rows(self, text):
        return [(e['target'], a) for e in self.p.static_line(text, 'ninja:test') for a in e['actions']]

    def stats(self, text):
        return [(t, a['stat_id'], a['value']) for t, a in self.rows(text) if a['type'] == 'MODIFY_STAT']

    def test_nature_descriptor_and_following_modifiers(self):
        for wording in ('water, fire and thunder chakra allies', 'thunder chakra nature allies'):
            rows = self.stats(f'Increases {wording} control resistance by 25%, defenses by 50%, attack by 30%.')
            self.assertEqual([r[1:] for r in rows], [('stat:control_resistance',25), ('stat:physical_defense',50), ('stat:strategy_defense',50), ('stat:attack',30)])
            self.assertTrue(all(t['side'] == 'ALLY' and t['include_self'] for t, _, _ in rows))
        rows = self.stats("Increases ally water, earth, and fire allies' control resistance by 25%, and damage rate by 30%.")
        self.assertTrue(all(set(r[0]['natures']) == {'WATER','EARTH','FIRE'} for r in rows))

    def test_real_chakra_and_unvalued_attributes(self):
        text = 'Increases self agility, HP and chakra by 60%, 92% speed, 60% HP.'
        talent = {'name':'Talent', 'original_text':{'text':text}, 'effects':self.p.static_line(text, 'ninja:test')}
        ninja_semantics.interpret_opening_attributes(talent)
        self.assertEqual([(a['stat_id'],a['value']) for e in talent['effects'] for a in e['actions']],
                         [('stat:agility',60), ('stat:power',60), ('stat:chakra',60), ('stat:speed',92), ('stat:hp',60)])
        rows = self.stats('Increases self agility, chakra and HP, 92% speed.')
        self.assertEqual([r[1:] for r in rows], [('stat:speed',92)])
        self.assertEqual(self.stats("Increases all allies' s. attack by 35%.")[0][1:], ('stat:s_attack',35))

    def test_none_is_a_nature_not_all_enemies(self):
        for word in ('inactivated','unactivated'):
            rows = self.stats(f"Decreases {word} chakra enemies' immunity to cc by 20%.")
            self.assertEqual(rows[0][0]['natures'], ['NONE'])
            self.assertEqual(rows[0][1:], ('stat:control_resistance',-20))
        rows = self.stats("Decreases unactivated and earth chakra enemies' speed by 5%.")
        self.assertEqual(set(rows[0][0]['natures']), {'NONE','EARTH'})

    def test_new_recipient_replaces_old_constraints_and_inherits_stat(self):
        for tail in ("supporters' attack by 40%", "supporters' by 40%"):
            rows = self.stats("Decreases enemy vanguard and assaulters' attack by 30%, and "+tail+'.')
            self.assertEqual(rows[0][0]['roles'], ['ASSAULTER','VANGUARD'])
            self.assertEqual(rows[1][0]['roles'], ['SUPPORT'])
            self.assertEqual([r[1:] for r in rows], [('stat:attack',-30),('stat:attack',-40)])
        rows = self.stats("Increases wind chakra allies' avoid injury by 25%, water chakra allies' defenses by 40%, fire chakra allies' final damage reduction by 20%.")
        self.assertEqual([r[0]['natures'] for r in rows], [['WIND'],['WATER'],['WATER'],['FIRE']])

    def test_resistance_identities_and_shields_are_distinct(self):
        rows = self.stats("Increases all allies' resistance to ignore defense by 45%, crit damage resistance by 50%, physical defense shield by 30%, strategy defense shield by 40%.")
        self.assertEqual([r[1:] for r in rows], [('stat:resistance_to_ignore_defense',45),('stat:crit_damage_resistance',50),('stat:physical_defense_shield',30),('stat:strategy_defense_shield',40)])
        self.assertEqual(self.stats('After being attacked, has 35% chance to make ally supporters enter CC-immune state for 2 rounds. 50% self-resistance to ignore defense.'), [({'side':'SELF','selection':'ALL'},'stat:resistance_to_ignore_defense',50)])

    def test_cc_wordings_keep_the_recipient(self):
        for label in ('avoid control','control resistance','control immunity','immunity to CC','immune control rate'):
            rows = self.stats(f"Increases water chakra allies' defenses by 50% and {label} by 25%.")
            self.assertEqual([r[1:] for r in rows], [('stat:physical_defense',50),('stat:strategy_defense',50),('stat:control_resistance',25)])
            self.assertTrue(all(r[0]['natures'] == ['WATER'] for r in rows))
        for clause,value in [('Immune to 45% control rate.',45),('Immune to enemies\' control rate by 30%.',30),('Immune to 50% enemy control rate.',50),('Immune control rate by 30%.',30)]:
            self.assertEqual(self.stats(clause), [({'side':'SELF','selection':'ALL'},'stat:control_resistance',value)])

    def test_percentage_and_categorical_immunities_are_separate(self):
        rows = self.rows('Immune to 45% control rate, fury reduction, death seal, charm and imprisonment.')
        self.assertEqual(rows[0][1]['stat_id'], 'stat:control_resistance')
        self.assertEqual(rows[0][1]['value'],45)
        self.assertEqual([a['mechanic_id'] for _,a in rows[1:]], ['mechanic:fury_reduction','mechanic:death_seal','mechanic:charm','mechanic:imprison'])
        self.assertTrue(all('value' not in a for _,a in rows[1:]))
        rows = self.rows('Decreases enemies\' healing rate by 40%, and gains immunity to petrification.')
        self.assertEqual(rows[-1][0]['side'],'SELF')
        self.assertEqual(rows[-1][1]['mechanic_id'],'mechanic:petrification')
        rows = self.rows('Talent Awakening 1: Immune to super dodge and s-super dodge.')
        self.assertEqual(len(rows),2)
        self.assertEqual(len(self.rows('Gains immunity to weakened state and charm.')),2)
        rows = self.rows('Temporal Rewind: Gains 30% block rate (can exceed cap), and immunity to disable.')
        self.assertEqual(rows[0][1]['stat_id'],'stat:block_rate')
        self.assertEqual(rows[-1][1]['mechanic_id'],'mechanic:disable')
        rows = self.stats("Increases water chakra allies' defenses by 50% and immune to 30% control rate.")
        self.assertTrue(all(r[0]['natures']==['WATER'] for r in rows))

    def test_control_rate_literal_is_preserved(self):
        rows = self.stats("Decreases earth chakra enemy supporters' control rate by 25%.")
        self.assertEqual(rows[0][1:], ('stat:control_rate',-25))
        self.assertEqual(rows[0][0]['roles'], ['SUPPORT'])
        self.assertEqual(rows[0][0]['natures'], ['EARTH'])

    def test_heal_and_dot(self):
        rows = self.stats("Increases water chakra allies' heal rate by 40%, avoid injury by 40%.")
        self.assertEqual([r[1:] for r in rows], [('stat:healing_rate',40),('stat:avoid_injury',40)])
        rows = self.rows("Decreases fire chakra enemies' dot damage by 30% (poison, ignite, power loss, orochi poison, vein damage, bleed, split, unification, safeguard, burst, scorching flame, incinerate each by 30% growth rate).")
        self.assertEqual(rows[0][1]['stat_id'], 'stat:dot_damage')
        self.assertEqual(rows[0][1]['value'],-30)
        self.assertEqual(rows[0][0]['natures'],['FIRE'])
        self.assertIn('status:poison',rows[0][1]['dot_types'])
        self.assertEqual(len(rows),1)
        self.assertIn('status:incinerate',rows[0][1]['dot_types'])

    def test_contextual_typo_and_no_scenario_inference(self):
        self.assertEqual(set(self.stats("Increases Eerth and wind chakra allies' hp by 20%.")[0][0]['natures']), {'EARTH','WIND'})
        self.assertEqual(self.rows('After being attacked, allies enter immune control state for 2 rounds.'), [])
        self.assertEqual(self.rows('After being attacked, has 30% chance to dispel allies\' debuffs, immune to freeze.'), [])

    def test_postposed_recipients_and_shared_coefficient(self):
        rows = self.stats('Increases damage rate by 35% for wind, thunder, and water allies.')
        self.assertEqual(len(rows), 1)
        self.assertEqual(set(rows[0][0]['natures']), {'WIND','THUNDER','WATER'})
        rows = self.stats('Increases self speed by 86%, 80% hp and defenses.')
        self.assertEqual([r[1:] for r in rows], [('stat:speed',86),('stat:hp',80),('stat:physical_defense',80),('stat:strategy_defense',80)])
        named = self.stats('Increases avoid injury by 30% and defenses by 40% for Baryon Naruto, Naruko, and Snow Sakura.')
        self.assertEqual([r[1:] for r in named], [('stat:avoid_injury',30),('stat:physical_defense',40),('stat:strategy_defense',40)])
        self.assertTrue(all(len(r[0]['character_group_ids']) == 3 for r in named))
        rows = self.stats("Increases all allies' P.DEF shield by 70%, and self defenses by 30%.")
        self.assertEqual(rows[0][1:], ('stat:physical_defense_shield',70))
        rows = self.stats("Increases main character's resistance to ignore defense by 40%.")
        self.assertTrue(rows[0][0]['is_main_character'])
        self.assertEqual(rows[0][1:], ('stat:resistance_to_ignore_defense',40))
        rows = self.stats("Increases ally vanguard/assaulters/supporters hp by 30%/50%/50%.")
        self.assertEqual([(r[0]['roles'],r[1:]) for r in rows], [(['VANGUARD'],('stat:hp',30)),(['ASSAULTER'],('stat:hp',50)),(['SUPPORT'],('stat:hp',50))])
        rows = self.stats("Increases all allies' speed by 112%, and hp (vanguard/assaulter/support) by 30%/30%/50%.")
        self.assertEqual([r[1:] for r in rows], [('stat:speed',112),('stat:hp',30),('stat:hp',30),('stat:hp',50)])
        rows = self.stats("Decreases enemy damage rate (vanguard/assaulter/support) by 25/50/30%.")
        self.assertEqual([(r[0]['roles'],r[1:]) for r in rows], [(['VANGUARD'],('stat:damage_rate',-25)),(['ASSAULTER'],('stat:damage_rate',-50)),(['SUPPORT'],('stat:damage_rate',-30))])
        rows = self.stats("Increases all allies' speed by 116%, s.attack by 35% (can exceed cap), and damage rate of vanguard/assaulters/support by 40/40/20%.")
        self.assertNotIn('roles',rows[1][0])
        self.assertEqual([r[1:] for r in rows], [('stat:speed',116),('stat:s_attack',35),('stat:damage_rate',40),('stat:damage_rate',40),('stat:damage_rate',20)])
        rows = self.stats("Decreases enemy supporters' physical defense by 30%, and vanguard/assaulters' strategy defense by 50/30%.")
        self.assertEqual([(r[0]['roles'],r[1:]) for r in rows], [(['SUPPORT'],('stat:physical_defense',-30)),(['VANGUARD'],('stat:strategy_defense',-50)),(['ASSAULTER'],('stat:strategy_defense',-30))])
        named = self.stats("Decreases ally (assaulter) Hashirama & Madara's avoid injury by 10%, and increases ally (vanguard) 7th Hokage & Final Sasuke's damage rate by 30%.")
        self.assertEqual([r[1:] for r in named], [('stat:avoid_injury',-10),('stat:damage_rate',30)])
        self.assertNotEqual(named[0][0]['character_group_ids'], named[1][0]['character_group_ids'])

    def test_bearer_enemy_attack_and_penetration_resistance(self):
        for phrase in ('Immune to 10% enemy attack.', "Immune to enemies' attack by 10%."):
            self.assertEqual(self.stats(phrase), [({'side':'SELF','selection':'ALL'},'stat:weaken_enemy_attack',10)])
        self.assertEqual(self.stats('Immune to 10% enemy attack reduction.')[0][1:],('stat:attack_reduction_resistance',10))
        for phrase in ('Immune to 30% penetration damage.', 'Immune to 30% rate penetration damage.', 'Immune to 30% pierce damage.'):
            self.assertEqual(self.stats(phrase)[0][1:], ('stat:penetration_damage_resistance',30))
        self.assertEqual(self.stats('Increases all allies resistance to penetration by 20%.')[0][1:],('stat:penetration_damage_resistance',20))
        self.assertEqual(self.stats("Increases assaulters' and supporters' resistance to penetration damage with 30% rate.")[0][0]['roles'],['SUPPORT','ASSAULTER'])
        self.assertEqual(self.stats('Increases self pierce damage by 50%.')[0][1:],('stat:penetration_damage',50))

    def test_special_stats_and_counter_aid(self):
        rows = self.stats('Increases self attack by 10%, and s.crit by 50%.')
        self.assertEqual(rows[-1][1:],('stat:s_crit',50))
        self.assertEqual(self.stats('Immune to 40% s.block.')[0][1:],('stat:s_block_resistance',40))
        self.assertEqual(self.stats('Increases self s.crit resistance by 35%.')[0][1:],('stat:s_crit_resistance',35))
        self.assertEqual(self.stats('Increases self S. Crit Resistance by 35%.')[0][1:],('stat:s_crit_resistance',35))
        self.assertEqual(self.stats('Increases self S. Block Resistance by 35%.')[0][1:],('stat:s_block_resistance',35))
        self.assertEqual(self.stats('Born with 25% s.crit.')[0][1:],('stat:s_crit',25))
        contextual=self.p.static_line('Born with 50% s.block (not effective in PvE).','ninja:test')
        self.assertEqual(contextual[0]['conditions'],[{'type':'BATTLE_MODE','mode':'PVP'}])
        self.assertEqual(self.stats("Decreases enemies' counter rate by 30%, and aid rate by 40%."),[({'side':'ENEMY','selection':'ALL'},'stat:counter_rate',-30),({'side':'ENEMY','selection':'ALL'},'stat:aid_rate',-40)])

    def test_conceptual_defense_immunity_total_damage_and_caps(self):
        rows = self.stats('Immune to 50% control rate and defenses, 150% reflect rate.')
        self.assertEqual([r[1:] for r in rows],[('stat:control_resistance',50),('stat:ignore_defense',50),('stat:reflect_resistance',150)])
        self.assertEqual(self.stats('Increases self total damage received by 50%.')[0][1:],('stat:final_damage_reduction',-50))
        rows = self.rows('Increases block rate by 30% (can exceed cap).')
        self.assertEqual(rows[0][0]['side'],'SELF')
        self.assertEqual(rows[0][1]['cap_policy'],'CAN_EXCEED_CAP')

    def test_gender_and_named_pronouns_preserve_scope(self):
        rows = self.stats("Decreases female enemies' speed by 5%, but increases their defenses by 20%.")
        self.assertEqual([r[1:] for r in rows],[('stat:speed',-5),('stat:physical_defense',20),('stat:strategy_defense',20)])
        self.assertTrue(all(r[0]['genders']==['FEMALE'] and r[0]['side']=='ENEMY' for r in rows))
        rows = self.stats("Increases ally Awakened Mitsuki's control resistance by 10%, but decreases his damage rate by 20%.")
        self.assertEqual(rows[0][0], rows[1][0])
        self.assertEqual(rows[0][0]['character_group_ids'],['group:ninja:awakened_mitsuki'])
        rows = self.stats("Increases Naruto allies' control resistance by 20%.")
        self.assertEqual(rows[0][0]['character_group_ids'],['group:ninja:naruto'])

    def test_event_and_permanent_immunity_are_separate(self):
        for phrase, chance, target, state in [
            ('After being attacked, has a 50% chance to dispel self debuffs, immune to imprison.',50,'SELF','imprison'),
            ("After being attacked, has 30% chance to dispel 2 random allies' debuffs, immune to freeze.",30,'ALLY','freeze')]:
            event=ninja_semantics.attacked_event(phrase)
            self.assertEqual(event['trigger'],'ON_BEING_ATTACKED')
            self.assertEqual(event['chance'],chance)
            self.assertEqual(event['target']['side'],target)
            actual_event=next(e for e in self.p.static_line(phrase,'ninja:test') if e['trigger']=='ON_BEING_ATTACKED')
            self.assertEqual(actual_event['chance_scope'],'PER_ACTIVATION')
            permanent = [(e['target'],a) for e in self.p.static_line(phrase,'ninja:test') if e['trigger']=='ALWAYS' for a in e['actions']]
            self.assertEqual(permanent,[({'side':'SELF','selection':'ALL'},{'type':'ADD_IMMUNITY','mechanic_id':'mechanic:'+state})])
        self.assertEqual(self.rows("Increases all allies' crit damage by 30%, immune to super dodge.")[-1][0]['side'],'SELF')

    def test_reactive_aid_keeps_event_target_value_and_unknown_duration(self):
        text="When attacked, decreases all allies' aid rate by 90%."
        events=self.p.static_line(text,'ninja:test')
        self.assertEqual(len(events),1)
        self.assertEqual(events[0]['trigger'],'ON_BEING_ATTACKED')
        self.assertEqual(events[0]['resolution_timing'],'AFTER_DAMAGE')
        self.assertEqual(events[0]['lifetime'],{'type':'UNSPECIFIED'})
        self.assertEqual(events[0]['target'],{'side':'ALLY','selection':'ALL','include_self':True})
        self.assertEqual(events[0]['actions'][0]['stat_id'],'stat:aid_rate')
        self.assertEqual(events[0]['actions'][0]['value'],-90)
        self.assertEqual(events[0]['source_text'],text)

    def test_penetration_damage_components_preserve_chance_basis_and_recipients(self):
        damage=ninja_semantics.penetration_actions("Attacks all enemies with 330% growth rate.\nDeals 70% physical penetration damage.")
        self.assertEqual(damage[0]['actions'],[{'type':'DEAL_DAMAGE','basis':'PHYSICAL_ATTACK','coefficient':70,'damage_type':'PIERCE'}])
        for phrase,select in [('Deals 45% penetration damage to enemy female ninjas.','ALL'),('Deals 80% physical penetration damage to the highest hp enemy.','HIGHEST'),('Upon death, deals 100% penetration damage to 1 random enemy.','RANDOM')]:
            event=ninja_semantics.penetration_actions(phrase)[0]
            self.assertEqual(event['target']['selection'],select)
        event=ninja_semantics.penetration_actions('70% chance to deal 50% penetration damage to enemies.')[0]
        self.assertEqual(event['chance'],70)
        event=ninja_semantics.penetration_actions('Fire chakra enemies are dealt 100% rate physical penetration damage, and enter incinerate.')[0]
        self.assertEqual(event['target']['natures'],['FIRE'])
        event=ninja_semantics.penetration_actions('Deals penetration damage to enemies with 40% rate, and makes 2 random enemies enter upwind.')[0]
        self.assertEqual(event['actions'][0]['coefficient'],40)
        self.assertEqual(event['target']['selection'],'ALL')
        self.assertEqual(ninja_semantics.penetration_actions('Deals 70% penetration damage.'),[])
        rows=ninja_semantics.skill_modifiers("Decreases enemies' counter rate by 40% and healing rate by 50% for 3 rounds.",self.p.stats)
        self.assertEqual(rows[0]['lifetime'],{'type':'TIMED','duration_rounds':3})
        rows=ninja_semantics.skill_modifiers("Increases all allies' attack by 30%, and aid rate by 40%.",self.p.stats)
        self.assertTrue(all(e['lifetime']=={'type':'UNSPECIFIED'} for e in rows))

    def test_in_battle_aura_is_an_ordinary_permanent_team_aura(self):
        team={'side':'ALLY','selection':'ALL','include_self':True}
        rows=self.stats("When this ninja is in battle, increases all allies' speed by 116%, hp by 30%, avoid injury and defenses by 40%.")
        self.assertEqual(rows,[(team,'stat:speed',116),(team,'stat:hp',30),(team,'stat:avoid_injury',40),
                               (team,'stat:physical_defense',40),(team,'stat:strategy_defense',40)])
        rows=self.stats("When in battle, increases all allies' speed by 112%, and damage rate by 30%.")
        self.assertEqual(rows,[(team,'stat:speed',112),(team,'stat:damage_rate',30)])
        effects=self.p.static_line("When in battle, increases all allies' speed by 112%, and damage rate by 30%.",'ninja:test')
        self.assertTrue(all(e['trigger']=='ALWAYS' and e['lifetime']=={'type':'WHILE_SOURCE_ACTIVE'} and not e['conditions'] for e in effects))

    def test_born_with_is_self_and_keeps_only_an_explicit_cap_permission(self):
        own={'side':'SELF','selection':'ALL'}
        self.assertEqual(self.stats('Born with 30% hp and 30% defenses.'),
                         [(own,'stat:hp',30),(own,'stat:physical_defense',30),(own,'stat:strategy_defense',30)])
        for text,stat,value in [('Born with 30% crit rate (can exceed cap).','stat:crit_rate',30),
                                ('Born with 40% crit (can exceed cap).','stat:crit_rate',40),
                                ('Born with 50% block rate (can exceed cap).','stat:block_rate',50)]:
            (target,action),=self.rows(text)
            self.assertEqual((target,action['stat_id'],action['value'],action['cap_policy']),(own,stat,value,'CAN_EXCEED_CAP'))
        (_,action),=self.rows('Born with 25% s.crit.')
        self.assertNotIn('cap_policy',action)
        # A PvE exclusion is a condition: only the PvP-conditioned effect exists.
        effects=self.p.static_line('Born with 50% s.block (not effective in PvE).','ninja:test')
        self.assertEqual([e['conditions'] for e in effects],[[{'type':'BATTLE_MODE','mode':'PVP'}]])

    def test_all_allies_ignore_enemy_defenses_is_a_team_ignore_defense(self):
        self.assertEqual(self.stats('All allies ignore 40% enemy defenses.'),
                         [({'side':'ALLY','selection':'ALL','include_self':True},'stat:ignore_defense',40)])

    def test_defense_shield_resistance_is_its_own_bearer_stat(self):
        own={'side':'SELF','selection':'ALL'}
        for text in ('Self resistance to defense shield by 25%.','Born with 25% resistance to defense shield.'):
            self.assertEqual(self.stats(text),[(own,'stat:defense_shield_resistance',25)])
        rule=next(r for r in self.p.stats['combat_rules'] if r['id']=='mechanic:defense_shield_resistance')
        self.assertIn('SUBTRACTS_PERCENTAGE_POINTS_NOT_MULTIPLICATIVE',rule['rules'])
        self.assertIn('BEARER_LOCAL',rule['rules'])
        self.assertIn('SOURCES_STACK_ADDITIVELY',rule['rules'])
        self.assertIn('NO_FLOOR_EFFECTIVE_COEFFICIENT_CAN_BE_NEGATIVE',rule['rules'])
        self.assertFalse(any('UNSPECIFIED' in r for r in rule['rules']))

    def test_lowest_hp_ally_is_one_ranked_ally_never_the_team(self):
        effects=self.p.static_line('Increases the avoid injury of the lowest hp ally by 50%.','ninja:test')
        self.assertEqual(len(effects),1)
        self.assertEqual(effects[0]['target'],{'side':'ALLY','selection':'LOWEST','include_self':True,
                                               'quantity':1,'ranking_key':'CURRENT_HP'})
        self.assertEqual([(a['stat_id'],a['value']) for a in effects[0]['actions']],[('stat:avoid_injury',50)])


if __name__ == '__main__': unittest.main()
