"""Rebuild this isolated review batch from the downloaded Discord originals.

Standard library only. Does not import, install, or modify the application catalogue.
Run crop-assets.ps1 after this script to create the lossless crops and provenance.
"""
from pathlib import Path
import hashlib
import json
import shutil

ROOT = Path(__file__).resolve().parent
DOWNLOADS = Path.home() / 'Downloads'
SERVER = '606786856411201566'
SOURCES = []
CROPS = []


def write(path, data):
    path = ROOT / path
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + '\n', encoding='utf-8')


def source(local, dest, thread, message, attachment, original_name, purpose):
    target = ROOT / dest
    target.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(DOWNLOADS / local, target)
    item = dict(path=dest, thread_id=thread, message_id=message,
                attachment_id=attachment, original_filename=original_name,
                message_url=f'https://discord.com/channels/{SERVER}/{thread}/{message}',
                attachment_url=f'https://cdn.discordapp.com/attachments/{thread}/{attachment}/{original_name}',
                sha256=hashlib.sha256(target.read_bytes()).hexdigest(),
                bytes=target.stat().st_size, purpose=purpose, original_intact=True)
    SOURCES.append(item)
    return dest


def crop(src, dest, x, y, w, h, identity, note='Canonical slot name; not an observed full item name.'):
    CROPS.append(dict(source=src, output=dest, box=dict(left=x, top=y, width=w, height=h),
                      identity=identity, assignment_note=note))
    return dest


def effect(stat, value, target='SELF', operation='ADD_PERCENT_POINTS', **extra):
    return dict(stat_id='stat:' + stat, value=value, target=target, operation=operation, **extra)


def effects(values, target='SELF', operation='ADD_PERCENT_POINTS', **extra):
    return [effect(k, v, target, operation, **extra) for k, v in values.items()]


def block(text, static=None, conditional=None, **extra):
    return dict(original_text=text, static_stat_plan=static or [], conditional_plan=conditional or [], **extra)


def save_entry(path, data):
    status_ids = {'shatter_storm': 'status:shatter_storm', 'strong': 'status:strong',
                  'chaotic_storm': 'status:chaotic_storm', 'heal_reduction': 'status:heal_forbid',
                  'upwind': 'status:upwind', 'corrosion': 'status:corrosion',
                  'armor_break': 'status:armor_break', 'super_defense': 'status:super_defense',
                  'super_armor': 'status:superarmor', 'acceleration': 'status:acceleration'}

    def bind_statuses(value):
        if isinstance(value, dict):
            if value.get('status') in status_ids:
                value['status_id'] = status_ids[value['status']]
            for child in list(value.values()):
                bind_statuses(child)
        elif isinstance(value, list):
            for child in value:
                bind_statuses(child)

    bind_statuses(data)
    write(path, dict(intake_format='review-preparation/1.0', capture_date='2026-11-13',
                     capture_timezone='Europe/Madrid', language='en', intake_only=True,
                     application_imported=False, review_status='CLARIFICATIONS_RECORDED',
                     clarification_file='user-clarifications.json', **data))


# Ninja originals and exact English descriptions, with Discord list separators removed.
hk_dir = 'ninjas/Vanguard/Hidan-Kakuzu'
hk_thread = '1560725954488172585'
hk_card = source('image (6).png', f'{hk_dir}/sources/stats-card.png', hk_thread,
                 '1560726088500518944', '1560726088546648094', 'image.png', 'STATS_CARD')
hk_gif = source('hkzombie.gif', f'{hk_dir}/skill/hkzombie.gif', hk_thread,
                '1560726165562331156', '1560726165226917908', 'hkzombie.gif', 'SKILL_PREVIEW')
hk_portrait = crop(hk_card, f'{hk_dir}/portrait/Hidan-Kakuzu-portrait.png', 27, 27, 79, 69, 'PORTRAIT')
hk_talent = """Immortal Body
Increases self agility, force, and hp (60%), 87% speed, 75% damage rate, 75% avoid injury, 50% hp, and 60% block rate.
Increases all allies' speed by 118%, defenses by 25%, resistance to ignore defense by 20%, attack by 30%, damage rate by 30%, final damage reduction by 30%, and hp by 35%.
Decreases all enemies' control rate by 25%, attack by 30%, damage rate by 35%, and punch rate by 45%.
After being attacked, has a 30% chance to dispel all allies' debuffs.
After death, revives once per battle with 60% hp and dispels all allies' debuffs.
Immune to 10% of enemy attack reduction, 55% control rate, 150% reflect rate, super dodge, and s-super dodge, death seed, fury reduction, imprison, and weakened state."""
hk_aw = """Talent Awakening 1: Power of Akatsuki
Born with 60% s.block rate (After successfully blocking an attack, reduces the attacker's current hp by 60%).
(Does not work in PvE)."""
hk_skill = """Beyond Death
Attacks all enemies with 330% growth rate.
Heals all allies with 50% rate.
Self enters (15%) shatter storm state for 2 rounds.
2 random allies enter (20%) strong state for 2 rounds.
2 random enemies enter (20%) chaotic storm state for 2 rounds.
2 random enemies enter (70%) heal reduction for 2 rounds.
Dispels all enemies' buffs.
Restores 68 self fury, 30 for allies."""
hk_static = effects(dict(agility=60, force=60, power=60, hp=50, speed=87, damage_rate=75, avoid_injury=75, block_rate=60))
hk_static += effects(dict(speed=118, physical_defense=25, strategy_defense=25,
                         resistance_to_ignore_defense=20, attack=30, damage_rate=30,
                         final_damage_reduction=30, hp=35), 'ALL_ALLIES')
hk_static += effects(dict(control_rate=-25, attack=-30, damage_rate=-35, punch_rate=-45), 'ALL_ENEMIES')
hk_static += effects(dict(attack_reduction_resistance=10, control_resistance=55, reflect_resistance=150))
save_entry(f'{hk_dir}/manifest.json', dict(
    category='NINJA', name='Hidan-Kakuzu', source_thread_name='Hidan&Kakuzu[Zombie]',
    source_card_name='Hidan&Kakuzu[Zombie]', role='VANGUARD', combat_type='NINJUTSU',
    source_card_combat_type='Great Jutsu', combat_type_mapping='Existing intake_pipeline.py maps Great Jutsu to NINJUTSU.',
    rating='SSR', source_card_origin='Other', release_year=2026, release_month=10,
    release_evidence=dict(message_id='1428457505922748537', channel_id='1058103959115546755',
                          line='Hidan-Kakuzu (October 2026)'),
    english_kit_url=f'https://discord.com/channels/{SERVER}/{hk_thread}/1560725957935898835',
    card_biography="One fights for Jashin. The other fights for money. Neither has much respect for death. With Hidan's deadly ritual and Kakuzu's five hearts, this infamous Akatsuki pair became one of the most relentless duos the shinobi world had ever faced",
    base_attributes=dict(force=dict(value=44000, growth=44), chakra=dict(value=24000, growth=24),
                         agility=dict(value=43500, growth=43.5), power=dict(value=435000, growth=43.5)),
    attribute_note='The card labels the fourth attribute HP. The current application stores this base attribute as Power; preserve the original HP label in evidence.',
    talent=block(hk_talent, hk_static, [
        dict(trigger='AFTER_BEING_ATTACKED', chance_percent=30, action='DISPEL_DEBUFFS', target='ALL_ALLIES'),
        dict(trigger='AFTER_DEATH', limit='ONCE_PER_BATTLE', action='REVIVE', hp_percent=60,
             additional_action='DISPEL_ALL_ALLIES_DEBUFFS')],
        immunity_terms=['super dodge', 's-super dodge', 'death seed', 'fury reduction', 'imprison', 'weakened state'],
        normalized_text=hk_talent.replace('agility, force, and hp (60%)','agility, force, and power (60%)'),
        source_wording_correction=dict(source_phrase='agility, force, and hp (60%)',
            normalized_attributes=['stat:agility','stat:force','stat:power'], value=60,
            separate_hp_bonus=50, authority='USER_CONFIRMED', clarification_id='HK-01')),
    talent_awakenings=[dict(stage='AW1', name='Power of Akatsuki', original_text=hk_aw,
        static_stat_plan=effects(dict(s_block=60), condition='PVP_ONLY'),
        battle_mode='PVP', works_in_pve=False,
        conditional_plan=[dict(trigger='AFTER_SUCCESSFUL_BLOCK', target='ATTACKER',
                               current_hp_reduction_percent=60, works_in_pve=False)],
        applicability_note='User confirmed this S.Block cannot occur in PvE; its 60% attacker-current-HP reduction is also excluded. Ordinary Block Rate from the base talent remains a separate effect.',
        clarification_id='HK-02')],
    special_skill=dict(name='Beyond Death', original_text=hk_skill, trigger='ON_SKILL_RELEASE',
        damage=[dict(target='ALL_ENEMIES', growth_percent=330)],
        healing=dict(target='ALL_ALLIES', rate_percent=50),
        statuses=[dict(status='shatter_storm', target='SELF', magnitude_percent=15, rounds=2),
                  dict(status='strong', target='RANDOM_ALLIES', count=2, magnitude_percent=20, rounds=2),
                  dict(status='chaotic_storm', target='RANDOM_ENEMIES', count=2, magnitude_percent=20, rounds=2),
                  dict(status='heal_reduction', target='RANDOM_ENEMIES', count=2, magnitude_percent=70, rounds=2)],
        dispel=dict(target='ALL_ENEMIES', kind='BUFFS'), fury=dict(self=68, allies=30)),
    normal_skill_status='NOT_DOCUMENTED_IN_ACQUIRED_SOURCES',
    assets=dict(portrait=hk_portrait, stats_card=hk_card, skill_preview=hk_gif),
    review_items=[]
))

se_dir = 'ninjas/Assaulter/Sesshomaru'
se_thread = '1570387175424528445'
se_card = source('image (7).png', f'{se_dir}/sources/stats-card.png', se_thread,
                 '1570833990808510657', '1570833990510841856', 'image.png', 'STATS_CARD')
se_gif = source('sesshooooo.gif', f'{se_dir}/skill/sesshooooo.gif', se_thread,
                '1570834065886810276', '1570834065265786970', 'sesshooooo.gif', 'SKILL_PREVIEW')
se_portrait = crop(se_card, f'{se_dir}/portrait/Sesshomaru-portrait.png', 27, 27, 79, 69, 'PORTRAIT')
se_talent = """Azure Fang
Increases self force, agility, and hp by 60%.
Born with 88% speed, 80% damage rate, 80% avoid injury rate, and 7% attack.
Increases all allies' speed by 120%, damage rate by 30%, hp by 40%, and attack by 33%.
Increases ally vanguards' block rate by 25%.
After being attacked, has a 30% chance to dispel buffs from all enemies.
Ignores 55% enemy control rate and 150% reflect rate.
Immune to super dodge, s-super dodge, death seed, fury reduction, poison wind, wind bound, and weakened state."""
se_aw1 = """Awakening lvl 1: Demonic Light Whip
Born with 10% ignore attack reduction and 20% ignore defense.
Increases all allies' control rate by 30%, final damage by 35%, and punch rate by 25%.
Decreases all enemies' attack by 18% and defense by 40%."""
se_aw2 = """Awakening lvl 2: Poison Claw
Born with 10% ignore attack reduction.
Increases all allies' final damage reduction by 40%, defense by 40%, and resistance to ignore defense by 30%.
Increases ally supporters' control immunity by 10%.
Decreases all enemies' control rate by 25%, attack by 33%, damage rate by 40%, and punch rate by 45%.
Awakening lvl 2 replaces awakening lvl 1."""
se_skill = """Frost Burial
Attacks all enemies with a 300% growth rate.
Deals 100% physical attack to the enemy with the highest hp.
Heals all allies with a 50% rate.
Makes 1 random enemy enter (20%) upwind state for 2 rounds.
Makes 2 random enemies enter (20%) corrosion state for 2 rounds.
Makes 2 random enemies enter (30%) armor break state for 2 rounds.
Dispels all allies' debuffs.
Restores 68 fury for self, 30 for allies."""
se_static = effects(dict(force=60, agility=60, power=60, speed=88, damage_rate=80, avoid_injury=80, attack=7))
se_static += effects(dict(speed=120, damage_rate=30, hp=40, attack=33), 'ALL_ALLIES')
se_static += effects(dict(block_rate=25), 'ALLY_VANGUARDS')
se_static += effects(dict(control_resistance=55, reflect_resistance=150))
save_entry(f'{se_dir}/manifest.json', dict(
    category='NINJA', name='Sesshomaru', role='ASSAULTER', combat_type='TAIJUTSU', rating='UR',
    collaboration=True, source_card_origin='Other', source_channel='assaulters',
    release_year=2026, release_month=11,
    release_evidence=dict(message_id='1570833914984005727', channel_id='1058103959115546755',
                          line='Sesshomaru (November 2026)'),
    english_kit_url=f'https://discord.com/channels/{SERVER}/{se_thread}/1570387192294015057',
    card_biography="Even Tenseiga's mercy cannot save a heart consumed by obsession",
    base_attributes=dict(force=dict(value=47500, growth=47.5), chakra=dict(value=24000, growth=24),
                         agility=dict(value=44500, growth=44.5), power=dict(value=440000, growth=44)),
    attribute_note='The card labels the fourth attribute HP; application base-attribute convention is Power.',
    talent=block(se_talent, se_static, [dict(trigger='AFTER_BEING_ATTACKED', chance_percent=30,
        action='DISPEL_BUFFS', target='ALL_ENEMIES')],
        normalized_text=se_talent.replace('force, agility, and hp by 60%','force, agility, and power by 60%'),
        source_wording_correction=dict(source_phrase='force, agility, and hp by 60%',
            normalized_attributes=['stat:force','stat:agility','stat:power'], value=60,
            authority='APPLICATION_OF_USER_CONFIRMED_ATTRIBUTE_DISTINCTION', clarification_id='HK-01',
            note='Same grouped attribute phrase as Hidan-Kakuzu. Does not change the separate all-allies HP +40%.'),
        immunity_terms=['super dodge', 's-super dodge', 'death seed', 'fury reduction', 'poison wind', 'wind bound', 'weakened state']),
    talent_awakenings=[
        dict(stage='AW1', name='Demonic Light Whip', original_text=se_aw1,
             static_stat_plan=effects(dict(attack_reduction_resistance=10, ignore_defense=20)) +
             effects(dict(control_rate=30, final_damage=35, punch_rate=25), 'ALL_ALLIES') +
             effects(dict(attack=-18, physical_defense=-40, strategy_defense=-40), 'ALL_ENEMIES')),
        dict(stage='AW2', name='Poison Claw', original_text=se_aw2, replaces='AW1',
             static_stat_plan=effects(dict(attack_reduction_resistance=10)) +
             effects(dict(final_damage_reduction=40, physical_defense=40, strategy_defense=40,
                          resistance_to_ignore_defense=30), 'ALL_ALLIES') +
             effects(dict(control_rate=-25, attack=-33, damage_rate=-40, punch_rate=-45), 'ALL_ENEMIES') +
             effects(dict(control_resistance=10), 'ALLY_SUPPORTERS'),
             semantic_evidence='docs/36-ninja-catalogue-semantics.md: percentual control-immunity translations share stat:control_resistance. This is not categorical immunity.')],
    awakening_storage_plan='Use one replaceable awakening effect group: AW1 adds it; AW2 replaces it completely. Do not retain AW1 ignore defense, final damage, punch rate or enemy defense reduction in AW2.',
    special_skill=dict(name='Frost Burial', original_text=se_skill, trigger='ON_SKILL_RELEASE',
        damage=[dict(target='ALL_ENEMIES', growth_percent=300),
                dict(target='HIGHEST_HP_ENEMY', physical_attack_percent=100)],
        healing=dict(target='ALL_ALLIES', rate_percent=50),
        statuses=[dict(status='upwind', target='RANDOM_ENEMIES', count=1, magnitude_percent=20, rounds=2),
                  dict(status='corrosion', target='RANDOM_ENEMIES', count=2, magnitude_percent=20, rounds=2),
                  dict(status='armor_break', target='RANDOM_ENEMIES', count=2, magnitude_percent=30, rounds=2)],
        dispel=dict(target='ALL_ALLIES', kind='DEBUFFS'), fury=dict(self=68, allies=30)),
    normal_skill_status='NOT_DOCUMENTED_IN_ACQUIRED_SOURCES',
    assets=dict(portrait=se_portrait, stats_card=se_card, skill_preview=se_gif), review_items=[]
))

for folder, talent, aws, skill in [(hk_dir, hk_talent, [hk_aw], hk_skill), (se_dir, se_talent, [se_aw1, se_aw2], se_skill)]:
    (ROOT / folder / 'sources' / 'english-kit.txt').write_text('\n\n'.join([talent, *aws, skill]) + '\n', encoding='utf-8')

# Legendary equipment: eight item identities, six simultaneous equipment slots.
legend_thread = '1484867389597286532'
eq_dir = 'equipment/legendary'
eq_base = source('image (4).png', f'{eq_dir}/sources/equipment-base.png', legend_thread,
                 '1569450871757082706', '1569450871413022880', 'image.png', 'EQUIPMENT_BASE_STATS_AND_BONUSES')
eq_r2 = source('r2legend.png', f'{eq_dir}/sources/equipment-r2.png', legend_thread,
               '1569450947489300622', '1569450947007086762', 'r2legend.png', 'EQUIPMENT_R2_STATS_AND_BONUSES')
eq_positions = [('Kunai', 165, 32, 90, 90), ('Shuriken', 271, 32, 90, 90),
                ('Armor', 699, 32, 88, 88), ('Headband', 798, 32, 89, 88),
                ('Scroll', 220, 244, 88, 88), ('Cloak', 748, 244, 89, 88),
                ('Boots', 220, 453, 89, 89), ('Belt', 748, 453, 89, 89)]
for stage, src, dx in [('BASE', eq_base, 0), ('R2', eq_r2, 2)]:
    for name, x, y, w, h in eq_positions:
        crop(src, f'{eq_dir}/assets/pieces/{stage}/{name}.png', x+dx, y, w, h, name.upper(),
             'Assigned by visible artwork: armor is left and headband right in the Physical Defense cell.' if name in ['Armor','Headband'] else 'Assigned by visible artwork and stat cell.')
eq_base_bonuses = {
    '2': block('Agility +25000, Force +25000, Attack +20%, Avoid injury rate +25%',
               effects(dict(agility=25000, force=25000), operation='ADD_FLAT') + effects(dict(attack=20, avoid_injury=25))),
    '4': block('Agility +35000, Force +35000, HP +25%, Final DMG +15%, Weaken enemy\u2019s ATK +33%, Decrease CC rate +15%. After being attacked, has a 50% chance to make 2 random allies enter Super Defense state (20%) for 2 rounds.',
               effects(dict(agility=35000, force=35000), operation='ADD_FLAT') + effects(dict(hp=25, final_damage=15, weaken_enemy_attack=33, control_resistance=15)),
               [dict(trigger='AFTER_BEING_ATTACKED', chance_percent=50, target='RANDOM_ALLIES', count=2, status='super_defense', magnitude_percent=20, rounds=2)]),
    '6': block('Power +60000, Damage Rate +35%, Final DMG Reduction +20%, Avoid injury rate +15%, Decrease CC rate +20%, Attack +13%. After using a skill, makes SELF enter Super Armor state for 2 rounds.',
               effects(dict(power=60000), operation='ADD_FLAT') + effects(dict(damage_rate=35, final_damage_reduction=20, avoid_injury=15, control_resistance=20, attack=13)),
               [dict(trigger='AFTER_USING_SKILL', target='SELF', status='super_armor', rounds=2)])}
eq_r2_bonuses = {
    '2': block('Agility +25000, Force +25000, Attack +22%, Avoid injury rate +30%',
               effects(dict(agility=25000, force=25000), operation='ADD_FLAT') + effects(dict(attack=22, avoid_injury=30))),
    '4': block('Agility +35000, Force +35000, HP +30%, Final DMG +20%, Weaken enemy\u2019s ATK +33%, Decrease CC rate +15%. After being attacked, has a 50% chance to make 2 random allies enter Super Defense state (20%) for 2 rounds.',
               effects(dict(agility=35000, force=35000), operation='ADD_FLAT') + effects(dict(hp=30, final_damage=20, weaken_enemy_attack=33, control_resistance=15)),
               eq_base_bonuses['4']['conditional_plan']),
    '6': block('Power +60000, Damage Rate +35%, Final DMG Reduction +25%, Avoid injury rate +15%, Decrease CC rate +20%, Attack +15%. After using a skill, makes SELF enter Super Armor state for 2 rounds.',
               effects(dict(power=60000), operation='ADD_FLAT') + effects(dict(damage_rate=35, final_damage_reduction=25, avoid_injury=15, control_resistance=20, attack=15)),
               eq_base_bonuses['6']['conditional_plan'])}
eq_stat = dict(Kunai='physical_attack', Shuriken='physical_attack', Armor='physical_defense',
               Headband='physical_defense', Scroll='strategy_attack', Cloak='strategy_defense', Boots='speed', Belt='power')
save_entry(f'{eq_dir}/manifest.json', dict(category='EQUIPMENT', name='Legendary', available_stages=['BASE','R2'],
    missing_stages=['R1'], stage_evidence='Unlabelled lower-stat card + explicitly labelled R2 Upgrade message; no R1 interpolation.',
    pieces=[dict(name=name, stat_id='stat:'+stat, values_by_stage=dict(BASE=790000 if name=='Belt' else 79000,
               R2=870000 if name=='Belt' else 87000), assets={s:f'{eq_dir}/assets/pieces/{s}/{name}.png' for s in ['BASE','R2']}) for name, stat in eq_stat.items()],
    bonuses_by_stage=dict(BASE=eq_base_bonuses, R2=eq_r2_bonuses),
    review_items=[], source_images=[eq_base, eq_r2]))

# Accessory pairs: source header values are per individual item, per the established intake convention.
slots = ['Headband','Necklace','Pendant','Amulet','Bangle','Bracelet','Gloves','Ring']
families = ['FORCE','FORCE','CHAKRA','CHAKRA','AGILITY','AGILITY','POWER','POWER']
acc_dir = 'accessories/legendary'
acc_base = source('image (5).png', f'{acc_dir}/sources/accessories-base.png', legend_thread,
                  '1570079406557364440', '1570079406536261722', 'image.png', 'ACCESSORY_BASE_STATS_AND_BONUSES')
acc_r1 = source('r1.png', f'{acc_dir}/sources/accessories-r1.png', legend_thread,
                '1570079468863754260', '1570079468481945691', 'r1.png', 'ACCESSORY_R1_STATS_AND_BONUSES')
legend_acc_boxes = [(185,32,77,78),(277,32,77,78),(720,32,77,78),(812,32,77,78),
                    (185,635,77,77),(277,635,77,77),(720,635,77,77),(812,635,77,77)]
for stage, src in [('BASE', acc_base), ('R1', acc_r1)]:
    for name, box in zip(slots, legend_acc_boxes):
        crop(src, f'{acc_dir}/assets/pieces/{stage}/{name}.png', *box, name.upper())


def acc_pieces(folder, stages):
    return [dict(slot=n.upper(), attribute_family=f, stat_id='stat:'+f.lower(),
                 values_by_stage={s:(v*10 if f=='POWER' else v) for s,v in stages.items()},
                 assets={s:f'{folder}/assets/pieces/{s}/{n}.png' for s in stages}) for n,f in zip(slots,families)]


def legend_acc_stage(refined):
    fd = 25 if refined else 20
    ignore = 70
    weaken = 25 if refined else 20
    common_text = f'Weaken enemy\u2019s DEF +70%. Weaken enemy\u2019s ATK +{weaken}%. Damage rate +35%. After using a skill, has a 50% chance to make ally Assaulters enter Acceleration state(15%) for 2 rounds (Cannot be dispelled)'
    return dict(pair_bonuses={
        'FORCE': block(f'Damage rate +40\nFinal DMG +{fd}%', effects(dict(damage_rate=40,final_damage=fd)),
                       unit_confirmation=dict(stat_id='stat:damage_rate',value=40,unit='PERCENT_POINTS',
                                              authority='USER_CONFIRMED',clarification_id='LA-01')),
        'CHAKRA': block(f'Attack +{30 if refined else 28}%\nAfter a skill, decreases 3 random enemies Defense(30%) for 2 rounds',
                       effects(dict(attack=30 if refined else 28)), [dict(trigger='AFTER_USING_SKILL', target='RANDOM_ENEMIES', count=3,
                       stat_ids=['stat:physical_defense','stat:strategy_defense'], value=-30, unit='PERCENT_POINTS', rounds=2)]),
        'AGILITY': block(f'Final DMG +{35 if refined else 30}%\nAfter a skill, makes 2 random enemies enter Corrosion state(20%) for 2 rounds',
                        effects(dict(final_damage=35 if refined else 30)), [dict(trigger='AFTER_USING_SKILL',target='RANDOM_ENEMIES',count=2,
                        status='corrosion',magnitude_percent=20,rounds=2)]),
        'POWER': block(f'Attack +{25 if refined else 23}%\nAfter a skill, deals {195 if refined else 180}% Strat.Attack to the enemy with the lowest HP',
                      effects(dict(attack=25 if refined else 23)), [dict(trigger='AFTER_USING_SKILL',target='LOWEST_HP_ENEMY',
                      strategy_attack_percent=195 if refined else 180)])},
        full_set_bonus=block(common_text, effects(dict(ignore_defense=ignore, weaken_enemy_attack=weaken, damage_rate=35)),
                     [dict(trigger='AFTER_USING_SKILL',chance_percent=50,target='ALLY_ASSAULTERS',status='acceleration',
                           magnitude_percent=15,rounds=2,dispellable=False)]))


save_entry(f'{acc_dir}/manifest.json', dict(category='ACCESSORY',name='Legendary',available_stages=['BASE','R1'],
    stage_evidence='Unlabelled lower-stat card + explicitly labelled R1 Upgrade message.',
    pieces=acc_pieces(acc_dir,dict(BASE=68000,R1=69500)),
    bonuses_by_stage=dict(BASE=legend_acc_stage(False),R1=legend_acc_stage(True)),
    source_images=[acc_base,acc_r1],review_items=[]))

# Warlord: only documented snapshots; no costs or future tiers are normalized.
war_thread = '1370360032075452496'
war_eq_dir='equipment/warlord'
war_card=source('Warlord.png',f'{war_eq_dir}/sources/equipment-base-and-ssr5.png',war_thread,
                '1370360077667536896','1370360077134987385','Warlord.png','EQUIPMENT_HEADER_AND_BASE_SSR5_BONUSES')
war_boxes=[('Shuriken',156,31,90,90),('Kunai',257,31,90,90),('Headband',655,31,90,90),('Armor',756,31,90,90),
           ('Scroll',206,237,90,90),('Cloak',705,237,90,90),('Boots',206,443,90,91),('Belt',705,443,90,91)]
for name,x,y,w,h in war_boxes:
    crop(war_card,f'{war_eq_dir}/assets/pieces/SOURCE/{name}.png',x,y,w,h,name.upper(),
         'USER_CONFIRMED: left Shuriken, right Kunai; Scroll beneath them. See WE-02 in user-clarifications.json.' if name in ['Kunai','Shuriken','Scroll'] else 'Canonical slot by visible artwork/stat cell; shared source artwork retained.')
war_base={
    '2':block('Aid Rate +20%, Force +8000, Agility +8000, Chakra +8000, Power +8000',effects(dict(aid_rate=20))+effects(dict(force=8000,agility=8000,chakra=8000,power=8000),operation='ADD_FLAT')),
    '4':block("Weaken enemy's DEF +30%, Weaken enemy's ATK +50%, Agility +12000",effects(dict(ignore_defense=30,weaken_enemy_attack=50))+effects(dict(agility=12000),operation='ADD_FLAT')),
    '6':block('Damage Rate +60%, Avoid-Injury Rate +50%, Agility +15000, Power +30000',effects(dict(damage_rate=60,avoid_injury=50))+effects(dict(agility=15000,power=30000),operation='ADD_FLAT'))}
war_r5={
    '2':block('Aid Rate +25%, Force +18000, Agility +18000, Chakra +18000, Power +35000, Punch Rate +30%',effects(dict(aid_rate=25,punch_rate=30))+effects(dict(force=18000,agility=18000,chakra=18000,power=35000),operation='ADD_FLAT')),
    '4':block("Weaken enemy's DEF +45%, Weaken enemy's ATK +50%, Agility +23000, HP +30%, CC Rate +5%, CC Resist +5%",effects(dict(ignore_defense=45,weaken_enemy_attack=50,hp=30,control_rate=5,control_resistance=5))+effects(dict(agility=23000),operation='ADD_FLAT')),
    '6':block('Damage Rate +75%, Avoid-Injury Rate +50%, Agility +20000, Power +120000, Attack +35%, CC Rate +8%, CC Resist +8%',effects(dict(damage_rate=75,avoid_injury=50,attack=35,control_rate=8,control_resistance=8))+effects(dict(agility=20000,power=120000),operation='ADD_FLAT'))}
save_entry(f'{war_eq_dir}/manifest.json',dict(category='EQUIPMENT',name='Warlord',user_requested_name='Warlords',
    documented_bonus_stages=['BASE','R5'],source_stage_labels=['Warlord Base','SSR5 Warlord'],
    missing_stages=['R1','R2','R3','R4'],future_stages_excluded=['R6'],
    header_stats=dict(physical_attack=71000,physical_defense=71000,strategy_attack=71000,strategy_defense=71000,speed=71000,power=710000),
    header_scope='INDIVIDUAL_PIECE_BASE_STATS',
    header_note='User confirmed intrinsic per-piece values, gained simply by equipping the piece: 71000 for each shown combat stat, Belt 710000 Power. Store these on the pieces independently of BASE/SSR5 set-bonus thresholds; no refinement scaling is inferred.',
    header_confirmation='WE-01',
    pieces=[dict(name=n,stat_id='stat:'+eq_stat[n],
                 base_stats=[dict(stat_id='stat:'+eq_stat[n],value=710000 if n=='Belt' else 71000)],
                 asset=f'{war_eq_dir}/assets/pieces/SOURCE/{n}.png') for n in eq_stat],
    bonuses_by_stage=dict(BASE=war_base,R5=war_r5),source_images=[war_card],review_items=[]))

war_acc_dir='accessories/warlord'
war_r1=source('wl_1.png',f'{war_acc_dir}/sources/accessories-r1.png',war_thread,
              '1381182142255730728','1381182142037364806','wl_1.png','ACCESSORY_R1_STATS_AND_BONUSES')
war_r2=source('wl_2.png',f'{war_acc_dir}/sources/accessories-r2.png',war_thread,
              '1381182252507070564','1381182252276252762','wl_2.png','ACCESSORY_R2_STATS_AND_BONUSES')
for stage,src,boxes in [
    ('R1',war_r1,[(73,21,54,55),(144,21,54,55),(336,20,54,55),(406,20,54,55),
                  (74,410,54,55),(143,410,54,55),(336,410,54,55),(406,410,54,55)]),
    ('R2',war_r2,[(73,21,54,55),(144,21,54,55),(336,20,54,55),(406,20,54,55),
                  (74,410,54,55),(143,410,54,55),(336,410,54,55),(406,410,54,55)])]:
    for name,box in zip(slots,boxes):
        crop(src,f'{war_acc_dir}/assets/pieces/{stage}/{name}.png',*box,name.upper())


def war_acc_stage(r2):
    pair={
      'FORCE':block('Force +55000; Attack +25%; CC resistance 40%; Avoid-Injury Rate +5%; Bonus damage after ATK +5%' if r2 else 'Force +40000; Attack +25%; CC resistance 40%; Avoid-Injury Rate +5%',
          effects(dict(force=55000 if r2 else 40000),operation='ADD_FLAT')+effects(dict(attack=25,control_resistance=40,avoid_injury=5))+ (effects(dict(final_damage=5)) if r2 else [])),
      'CHAKRA':block('Chakra +55000; Attack +25%; Damage Rate +30%; Damage taken reduction +5%' if r2 else 'Chakra +40000; Attack +25%; Damage Rate +30%',
          effects(dict(chakra=55000 if r2 else 40000),operation='ADD_FLAT')+effects(dict(attack=25,damage_rate=30))+(effects(dict(final_damage_reduction=5)) if r2 else [])),
      'AGILITY':block('Agility +55000; Attack +15%; Avoid-Injury Rate +30%; Bonus damage after ATK +5%; Control skill success rate +25%' if r2 else 'Agility +40000; Attack +25%; Avoid-Injury Rate +25%; Control skill success rate +10%',
          effects(dict(agility=55000 if r2 else 40000),operation='ADD_FLAT')+effects(dict(attack=15 if r2 else 25,avoid_injury=30 if r2 else 25,control_rate=25 if r2 else 10))+(effects(dict(final_damage=5)) if r2 else [])),
      'POWER':block('Power +105000; HP +30%; Control skill success rate +30%; Damage taken reduction +5%; Damage rate +5%' if r2 else 'Power +90000; HP +30%; Control skill success rate +30%; Damage taken reduction +5%',
          effects(dict(power=105000 if r2 else 90000),operation='ADD_FLAT')+effects(dict(hp=30,control_rate=30,final_damage_reduction=5))+(effects(dict(damage_rate=5)) if r2 else []))}
    full_text='Weaken enemy ATK +30%; Weaken enemy DEF +30%; Avoid-Injury Rate +30%; Damage Rate +25%; CC resistance +30%; Bonus damage after ATK +5%; HP +10%; Attack +10%' if r2 else 'Weaken enemy ATK +30%; Weaken enemy DEF +30%; Avoid-Injury Rate +25%; Damage Rate +25%; CC resistance +30%; Bonus damage after ATK +5%; HP +5%'
    full=block(full_text,effects(dict(weaken_enemy_attack=30,ignore_defense=30,avoid_injury=30 if r2 else 25,damage_rate=25,final_damage=5,hp=10 if r2 else 5))+(effects(dict(attack=10)) if r2 else []))
    full['static_stat_plan']+=effects(dict(control_resistance=30))
    return dict(pair_bonuses=pair,full_set_bonus=full,
                aggregation_confirmation=dict(authority='USER_CONFIRMED',clarification_id='WA-01',
                    force_pair_cc_resistance=40,full_set_cc_resistance=30,complete_set_cc_resistance=70,
                    note='The repeated 8-effect text is one complete-set bonus. Add it once to active pair bonuses; do not attach +40 CC Resistance to the Power pair.'))


save_entry(f'{war_acc_dir}/manifest.json',dict(category='ACCESSORY',name='Warlord',user_requested_name='Warlords',
    available_stages=['R1','R2'],missing_stages=['BASE'],future_stages_excluded=['R3'],
    stage_evidence='R1 and R2 labels visible on the actual icons.',
    pieces=acc_pieces(war_acc_dir,dict(R1=60000,R2=65000)),
    bonuses_by_stage=dict(R1=war_acc_stage(False),R2=war_acc_stage(True)),
    source_images=[war_r1,war_r2],review_items=[]))

write('sources.json',dict(capture_date='2026-11-13',source_server='Ninja World online',server_id=SERVER,
    method='Authenticated read-only Discord UI/DOM and original attachment downloads; manual English transcription.',
    text_transcription_note='Discord list-separator commas and empty lines removed; English wording and numeric values retained. Image text is manually transcribed.',
    original_files=SOURCES,
    excluded_cost_attachments=['warlordup.png','nwwl1.png','nwwl.png'],
    release_evidence=[dict(channel_id='1058103959115546755',message_id='1428457505922748537',line='Hidan-Kakuzu (October 2026)'),
                      dict(channel_id='1058103959115546755',message_id='1570833914984005727',line='Sesshomaru (November 2026)')]))
write('crop-plan.json',dict(operation='LOSSLESS_PIXEL_CROP',coordinate_system='Zero-based native pixels; left/top plus width/height. No resampling.',
                          frame_preserved=True,resized=False,background_removed=False,crops=CROPS))
write('user-clarifications.json',dict(authority='DIRECT_USER_CLARIFICATION',language='en',
    recorded_date='2026-11-13',original_source_files_unchanged=True,decisions=[
    dict(id='HK-01',resolution='The grouped Agility/Force/HP +60% phrase means Agility/Force/Power +60%. Hidan-Kakuzu also has a separate self HP +50% bonus. Do not turn Power into HP or sum them as +110% HP.',
         related_application='Apply the same confirmed attribute distinction to the equivalent Force/Agility/HP +60% phrase in Sesshomaru; keep his all-allies HP +40% separate.'),
    dict(id='HK-02',resolution='Hidan-Kakuzu cannot perform this S.Block in PvE. Both the awakening S.Block and its 60% attacker-current-HP reduction are PvP-only. His ordinary talent Block Rate is separate.'),
    dict(id='LA-01',resolution='Legendary accessory Force-pair Damage Rate +40 means +40 percentage points, at both documented stages.'),
    dict(id='WA-01',resolution='Warlord Force pair grants CC Resistance +40%; completing all eight accessories adds +30% once, giving +70% combined. Force and Power are distinct. The repeated 8-effect blocks are the same one full-set bonus.',
         correction_to_prior_analysis='The previously claimed Power-quadrant discrepancy was an extraction error; it is not used as source data.'),
    dict(id='WE-01',resolution='Warlord chart headers are intrinsic individual-piece stats, not 2/4/6-piece bonuses: 71000 Physical Attack for Kunai/Shuriken, 71000 Physical Defense for Headband/Armor, 71000 Strategy Attack for Scroll, 71000 Strategy Defense for Cloak, 71000 Speed for Boots, and 710000 Power for Belt.'),
    dict(id='WE-02',resolution='Warlord artwork confirmed: Shuriken left, Kunai right, Scroll underneath.')]))
write('review-queue.json',dict(items=[],resolved_ids=['HK-01','HK-02','LA-01','WA-01','WE-01','WE-02'],
    resolution_file='user-clarifications.json',
    note='The six clarification questions are resolved. Missing source stages and undocumented Normal Skills remain intentionally absent; this batch has not been imported or comprehensively approved as application content.'))

from game_evidence import reconcile
reconcile(ROOT, CROPS)
write('crop-plan.json',dict(operation='LOSSLESS_PIXEL_CROP',coordinate_system='Zero-based native pixels; left/top plus width/height. No resampling.',
                          frame_preserved=True,resized=False,background_removed=False,crops=CROPS))
print(json.dumps(dict(entries=6,original_files=len(SOURCES),planned_crops=len(CROPS),root=str(ROOT))))
