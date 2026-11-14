"""Build the reviewed November additions as a conservative cumulative package.

Reads the isolated preparation and the prior official package. Never writes application
databases. Existing content/media are unchanged; no refinement stages are interpolated.
"""
import argparse
import copy
import hashlib
import json
from pathlib import Path
import os
import re
import shutil

REPO = Path(__file__).resolve().parents[1]
PREP = REPO / 'data/intake/2026-11-13-preparation'
PRIOR = REPO / 'data/intake/package'
VERSION = '2026.11.13-november-additions'
PAIRS = dict(FORCE=['HEADBAND','NECKLACE'],CHAKRA=['PENDANT','AMULET'],
             AGILITY=['BANGLE','BRACELET'],POWER=['GLOVES','RING'])


def read(path):
    return json.loads(path.read_text(encoding='utf-8-sig'))


def write(path, value):
    path.parent.mkdir(parents=True,exist_ok=True)
    path.write_text(json.dumps(value,indent=2,ensure_ascii=False)+'\n',encoding='utf-8')


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def copy_media(source, target):
    target.parent.mkdir(parents=True,exist_ok=True)
    if target.exists():
        if sha(source)!=sha(target):
            raise ValueError(f'Existing package media differs: {target}')
        return
    try:
        os.link(source,target)
    except OSError:
        shutil.copyfile(source,target)


def target(code, count=None):
    if code=='SELF':
        return dict(side='SELF',selection='ALL')
    side='ENEMY' if 'ENEM' in code else 'ALLY'
    out=dict(side=side,selection='ALL')
    if side=='ALLY':
        out['include_self']=True
    if code.startswith('RANDOM'):
        out.update(selection='RANDOM',quantity=count)
    if code in ['HIGHEST_HP_ENEMY','LOWEST_HP_ENEMY']:
        out.update(selection=code.split('_')[0],quantity=1,ranking_key='CURRENT_HP')
    for word, role in [('VANGUARDS','VANGUARD'),('SUPPORTERS','SUPPORT'),('ASSAULTERS','ASSAULTER')]:
        if code.endswith(word):
            out['roles']=[role]
    return out


class Builder:
    def __init__(self, out):
        self.out=out
        self.seq=0
        self.assets=read(PRIOR/'assets.json')
        self.notes=[]

    def effect(self, owner, actions, source, to='SELF', trigger='ALWAYS', rounds=None,
               chance=None, timing='IMMEDIATE', conditions=None, count=None):
        self.seq+=1
        e=dict(id=f'effect:november:{owner}:{self.seq}',trigger=trigger,resolution_timing=timing,
               lifetime=dict(type='TIMED',duration_rounds=rounds) if rounds else
                        dict(type='WHILE_SOURCE_ACTIVE' if trigger=='ALWAYS' else 'INSTANT'),
               target=target(to,count),conditions=conditions or [],actions=actions,
               calculation_support='FULL' if trigger=='ALWAYS' else 'NONE',source_text=source)
        if chance is not None:
            e['chance']=chance
        return e

    def stat_effects(self, owner, rows, source):
        result=[]
        for row in rows:
            action={k:row[k] for k in ['stat_id','operation','value']}
            action.update(type='MODIFY_STAT',stacking_rule='ADDITIVE')
            conditions=[dict(type='BATTLE_MODE',mode='PVP')] if row.get('condition')=='PVP_ONLY' else []
            result.append(self.effect(owner,[action],source,row['target'],conditions=conditions))
        return result

    def conditional(self, owner, p, source):
        event=p.get('trigger')
        attacked=event=='AFTER_BEING_ATTACKED'
        if event not in ['AFTER_BEING_ATTACKED','AFTER_USING_SKILL']:
            return []
        actions=[]
        if p.get('status_id'):
            a=dict(type='APPLY_STATUS',status_id=p['status_id'],duration_rounds=p['rounds'])
            if 'magnitude_percent' in p:
                a['magnitude']=p['magnitude_percent']
            if p.get('dispellable') is False:
                a['removal_policy']='UNDISPELLABLE'
            actions=[a]
        elif p.get('action') in ['DISPEL_BUFFS','DISPEL_DEBUFFS']:
            actions=[dict(type='CLEANSE_DEBUFFS' if p['action']=='DISPEL_DEBUFFS' else 'DISPEL_BUFFS')]
        elif p.get('stat_ids'):
            actions=[dict(type='MODIFY_STAT',stat_id=s,operation='ADD_PERCENT_POINTS',value=p['value'],
                          stacking_rule='ADDITIVE') for s in p['stat_ids']]
        elif 'strategy_attack_percent' in p:
            actions=[dict(type='DEAL_DAMAGE',basis='STRATEGY_ATTACK',coefficient=p['strategy_attack_percent'],damage_type='NORMAL')]
        if not actions:
            return []
        e=self.effect(owner,actions,source,p['target'],trigger='ON_ATTACKED' if attacked else 'ON_SKILL',
                      rounds=p.get('rounds'),chance=p.get('chance_percent'),
                      timing='AFTER_ATTACK_ACTION' if attacked else 'AFTER_SKILL',count=p.get('count'))
        if attacked:
            e.update(requires_source_alive=True,activation_scope='PER_ATTACK_ACTION')
        return [e]

    def bonus(self, owner, b, stage):
        out=dict(stage=stage,source_text=b['original_text'],
                 effects=self.stat_effects(owner,b['static_stat_plan'],b['original_text']))
        for p in b.get('conditional_plan',[]):
            out['effects']+=self.conditional(owner,p,b['original_text'])
        # Evidence is a serialized string so intake descriptors are not mistaken for runtime actions.
        out['documented_mechanics_json']=json.dumps(b,ensure_ascii=False)
        return out

    def media(self, src, entity, role, label):
        src=PREP/src
        aid='asset:november:'+label
        relative='november-2026/'+label.replace(':','/')+src.suffix.lower()
        assert not any(a['id']==aid for a in self.assets['assets'])
        self.assets['assets'].append(dict(id=aid,relative_path=relative,
                                         media_type='image/gif' if src.suffix.lower()=='.gif' else 'image/png'))
        self.assets['entity_assets'].append(dict(entity_id=entity,role=role,asset_id=aid))
        copy_media(src,self.out/'assets'/relative)
        return aid

    def ninja(self,path,thread):
        m=read(PREP/path)
        ident='ninja:source_'+thread
        owner='ninja_'+thread
        t=m['talent']
        talent=dict(name=t['original_text'].splitlines()[0],
            original_text=dict(text=t['original_text'],language='en',provenance=m['english_kit_url']),
            effects=self.stat_effects(owner,t['static_stat_plan'],t['original_text']),
            normalized_text=t['normalized_text'])
        for p in t['conditional_plan']:
            talent['effects']+=self.conditional(owner,p,t['original_text'])
        immunity_map={'super dodge':'super_dodge','s-super dodge':'s_super_dodge','death seed':'death_seed',
                      'fury reduction':'fury_reduction','imprison':'imprison','weakened state':'weakened_state',
                      'poison wind':'poisonous_wind','wind bound':'wind_bound'}
        for term in t['immunity_terms']:
            talent['effects'].append(self.effect(owner,[dict(type='ADD_IMMUNITY',mechanic_id=immunity_map[term])],
                                                  t['original_text']))
        s=m['special_skill']
        skill=dict(id=f'skill:november:{owner}:special',name=s['name'],
            original_text=dict(text=s['original_text'],language='en',provenance=m['english_kit_url']),effects=[])
        # Use the existing curated Ninja contract: main skill growth is a PRIMARY_ATTACK
        # damage coefficient. This declares the component without simulating its damage.
        for hit in s['damage']:
            if 'growth_percent' in hit:
                skill['effects'].append(self.effect(owner,[dict(type='DEAL_DAMAGE',basis='PRIMARY_ATTACK',
                    coefficient=hit['growth_percent'],damage_type='NORMAL')],s['original_text'],
                    hit['target'],trigger='ON_SKILL'))
            elif 'physical_attack_percent' in hit:
                skill['effects'].append(self.effect(owner,[dict(type='DEAL_DAMAGE',basis='PHYSICAL_ATTACK',
                    coefficient=hit['physical_attack_percent'],damage_type='NORMAL')],s['original_text'],
                    hit['target'],trigger='ON_SKILL'))
        skill['effects'].append(self.effect(owner,[dict(type='HEAL',rate=s['healing']['rate_percent'])],
                                             s['original_text'],'ALL_ALLIES',trigger='ON_SKILL'))
        for status in s['statuses']:
            skill['effects'].append(self.effect(owner,[dict(type='APPLY_STATUS',status_id=status['status_id'],
                duration_rounds=status['rounds'],magnitude=status['magnitude_percent'])],s['original_text'],
                status['target'],trigger='ON_SKILL',rounds=status['rounds'],count=status.get('count')))
        disp=s['dispel']
        skill['effects'].append(self.effect(owner,[dict(type='CLEANSE_DEBUFFS' if disp['kind']=='DEBUFFS' else 'DISPEL_BUFFS')],
                                             s['original_text'],disp['target'],trigger='ON_SKILL'))
        skill['effects'].append(self.effect(owner,[dict(type='RESTORE_FURY',value=s['fury']['self'])],
                                             s['original_text'],'SELF',trigger='ON_SKILL'))
        ally_fury=self.effect(owner,[dict(type='RESTORE_FURY',value=s['fury']['allies'])],
                              s['original_text'],'ALL_ALLIES',trigger='ON_SKILL')
        ally_fury['target']['include_self']=False
        skill['effects'].append(ally_fury)
        skill['growth_rate']=s['damage'][0]['growth_percent']
        skill['target_description']='All enemies'
        skill['documented_mechanics_json']=json.dumps(s,ensure_ascii=False)
        aws=[]
        group=f'group:november:{owner}:awakening'
        for aw in m['talent_awakenings']:
            aws.append(dict(stage=aw['stage'],name=aw['name'],
                original_text=dict(text=aw['original_text'],language='en',provenance=m['english_kit_url']),
                operations=[dict(type='REPLACE_EFFECT_GROUP' if aw.get('replaces') else 'ADD_EFFECT_GROUP',
                                 group_id=group,effects=self.stat_effects(owner,aw['static_stat_plan'],aw['original_text']))],
                documented_mechanics_json=json.dumps(aw,ensure_ascii=False)))
        notes=[dict(field='talent',source=m['english_kit_url'],validation='USER_CONFIRMED',
                    note='The grouped Force/Agility/HP +60% phrase means Force/Agility/Power +60%. Original wording is preserved; separate HP modifiers stay HP.'),
               dict(field='skills',source=m['english_kit_url'],validation='SOURCE_DOCUMENTED',
                    note='Main hit growth is documented literally. Normal attack details are unavailable. Conditional combat effects are declarative and not a combat simulation.')]
        if thread=='1560725954488172585':
            notes.append(dict(field='talent_awakenings',source=m['english_kit_url'],validation='USER_CONFIRMED',
                note='AW1 S.Block is PvP-only. After a successful block it removes 60% of the attacker current HP. Revival once per battle restores 60% HP and cleanses all allies. These two mechanics remain documented in source text; this engine does not execute them.'))
        d=dict(schema_version='0.4',kind='ninja_definition',id=ident,name=m['name'],role=m['role'],
               combat_type=m['combat_type'],base_attributes=m['base_attributes'],rating=m['rating'],
               release_year=m['release_year'],release_month=m['release_month'],biography=m['card_biography'],
               talent=talent,skills=[skill],talent_awakenings=aws,editorial_notes=notes,
               catalogue_identity=dict(namespace='discord-role-thread',key=thread),
               documented_mechanics_json=json.dumps(m,ensure_ascii=False))
        for key,role in [('portrait','PORTRAIT'),('stats_card','STATS_CARD'),('skill_preview','SKILL_PREVIEW')]:
            self.media(m['assets'][key],ident,role,owner+':'+key)
        return d

    def equipment(self,slug):
        m=read(PREP/f'equipment/{slug}/manifest.json')
        owner='equipment_'+slug
        stages=m.get('available_stages',['BASE','R5'])
        d=dict(schema_version='0.4',kind='equipment_set_definition',id='equipment_set:'+slug,
               name=m['name'],progression_stage_of_source='BASE',pieces=[],set_bonuses=[],variants=[])
        for p in m['pieces']:
            name=p['name']
            pid=f'equipment_piece:{slug}_{name.lower()}'
            vals=p['values_by_stage']
            piece=dict(id=pid,slot='WEAPON' if name in ['Kunai','Shuriken','Scroll'] else name.upper(),
                       stats=[dict(stat_id=p['stat_id'],value=vals['BASE'])])
            if piece['slot']=='WEAPON':
                piece['weapon_kind']=name.upper()
            d['pieces'].append(piece)
            self.media(p.get('asset') or p['assets']['BASE'],pid,'ITEM_IMAGE',owner+':'+name.lower())
        for stage in stages:
            bonuses=[]
            for n,b in m['bonuses_by_stage'][stage].items():
                bb=self.bonus(owner,b,stage)
                bb['required_pieces']=int(n)
                bonuses.append(bb)
            if stage=='BASE':
                d['set_bonuses']=bonuses
            else:
                d['variants'].append(dict(stage=stage,piece_stats=[dict(piece_id=p['id'],stats=[dict(
                    stat_id=source['stat_id'],value=source['values_by_stage'][stage])])
                    for p,source in zip(d['pieces'],m['pieces'])],set_bonuses=bonuses))
        d['documented_mechanics_json']=json.dumps(m,ensure_ascii=False)
        return d

    def accessory(self,slug):
        m=read(PREP/f'accessories/{slug}/manifest.json')
        owner='accessories_'+slug
        d=dict(schema_version='0.4',kind='accessory_set_definition',id='accessory_set:'+slug,
               name=m['name'],progression_stage_of_source='BASE',pieces=[],pair_bonuses=[],full_set_bonus=None,variants=[])
        for p in m['pieces']:
            pid=f'accessory_piece:{slug}_{p["slot"].lower()}'
            d['pieces'].append(dict(id=pid,name=p['slot'].title(),slot=p['slot'],attribute_family=p['attribute_family'],
                                   stats=[dict(stat_id=p['stat_id'],value=p['values_by_stage']['BASE'])]))
            self.media(p['assets']['BASE'],pid,'ITEM_IMAGE',owner+':'+p['slot'].lower())
        for stage in m['available_stages']:
            bs=m['bonuses_by_stage'][stage]
            pairs=[]
            for family,b in bs['pair_bonuses'].items():
                pb=self.bonus(owner,b,stage)
                pb.update(category=family,required_slots=PAIRS[family])
                # Preserve the source's missing '%' while recording its confirmed unit.
                if slug=='legendary' and family=='FORCE':
                    pb['editorial_notes']=[dict(field='Damage Rate',source='User clarification LA-01',
                        validation='USER_CONFIRMED',note='Source says Damage rate +40; confirmed as +40 percentage points.')]
                pairs.append(pb)
            full=self.bonus(owner,bs['full_set_bonus'],stage)
            full['required_pieces']=8
            if stage=='BASE':
                d.update(pair_bonuses=pairs,full_set_bonus=full)
            else:
                d['variants'].append(dict(stage=stage,piece_stats=[dict(piece_id=p['id'],stats=[dict(
                    stat_id=source['stat_id'],value=source['values_by_stage'][stage])])
                    for p,source in zip(d['pieces'],m['pieces'])],pair_bonuses=pairs,full_set_bonus=full))
        d['documented_mechanics_json']=json.dumps(m,ensure_ascii=False)
        return d


def main():
    parser=argparse.ArgumentParser()
    parser.add_argument('--output',type=Path,default=REPO/'data/intake/2026-11-13-update/package')
    args=parser.parse_args()
    out=args.output.resolve()
    if out==PRIOR or not out.is_relative_to(REPO):
        raise ValueError('Output must be a new package directory inside the repository')
    b=Builder(out)
    manifest=read(PRIOR/'catalogue.json')
    for filename in manifest['content_files']:
        dest=out/filename
        dest.parent.mkdir(parents=True,exist_ok=True)
        shutil.copyfile(PRIOR/filename,dest)
    for a in b.assets['assets']:
        copy_media(PRIOR/'assets'/a['relative_path'],out/'assets'/a['relative_path'])
    docs=[b.ninja('ninjas/Vanguard/Hidan-Kakuzu/manifest.json','1560725954488172585'),
          b.ninja('ninjas/Assaulter/Sesshomaru/manifest.json','1570387175424528445'),
          b.equipment('legendary'),b.equipment('warlord'),b.accessory('legendary'),b.accessory('warlord')]
    for doc in docs:
        filename='content/'+doc['id'].replace(':','_')+'.json'
        assert filename not in manifest['content_files']
        manifest['content_files'].append(filename)
        write(out/filename,doc)
    manifest['pack_version']=VERSION
    write(out/'catalogue.json',manifest)
    write(out/'assets.json',b.assets)
    shutil.copyfile(PRIOR/manifest['stats_file'],out/manifest['stats_file'])
    # Preserve all reviewed source records and stage-specific crops as evidence, without
    # changing the existing app's one representative ITEM_IMAGE per stable piece contract.
    for path in PREP.rglob('*'):
        if path.is_file() and (path.suffix in ['.json','.txt','.md'] or '/assets/pieces/' in path.as_posix()):
            relative=path.relative_to(PREP)
            dest=out/'evidence/november-2026'/relative
            dest.parent.mkdir(parents=True,exist_ok=True)
            shutil.copyfile(path,dest)
    needed=['catalogue.json',manifest['stats_file'],'assets.json',*manifest['content_files']]
    needed += ['assets/'+a['relative_path'] for a in b.assets['assets']]
    write(out/'integrity.json',dict(files={p:sha(out/p) for p in sorted(needed)}))
    report=dict(pack_version=VERSION,prior_definitions=len(read(PRIOR/'catalogue.json')['content_files']),
                total_definitions=len(manifest['content_files']),added_ids=[d['id'] for d in docs],
                total_assets=len(b.assets['assets']),new_registered_assets=len(b.assets['assets'])-len(read(PRIOR/'assets.json')['assets']),
                equipment_warlord_stages=['BASE','R5'],accessory_warlord_stages=['BASE','R1','R2'],
                representative_piece_images='Current BASE crops; historical refinement crops preserved in evidence.',
                unchanged_prior_content=all((PRIOR/f).read_bytes()==(out/f).read_bytes() for f in read(PRIOR/'catalogue.json')['content_files']))
    write(out.parent/'build-report.json',report)
    print(json.dumps(report,indent=2))


if __name__=='__main__':
    main()
