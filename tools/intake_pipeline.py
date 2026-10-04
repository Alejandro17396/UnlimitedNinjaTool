"""Read-only Intake -> portable catalogue package. Never imports or edits Intake.

Run with python -B tools/intake_pipeline.py --intake PATH --output PATH.
Identity mappings and corrections belong to the application repository, not the source.
"""
import argparse
import collections
import copy
import hashlib
import json
import re
import shutil
from pathlib import Path

import display_text

REPO = Path(__file__).resolve().parents[1]
PAIRS = {'FORCE':['HEADBAND','NECKLACE'], 'CHAKRA':['PENDANT','AMULET'],
         'AGILITY':['BANGLE','BRACELET'], 'POWER':['GLOVES','RING']}

def read(path):
    return json.loads(path.read_text(encoding='utf-8-sig'))

def write(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value, ensure_ascii=False, indent=2)+'\n', encoding='utf-8')

def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def slug(value):
    return re.sub(r'[^a-z0-9]+', '_', value.lower()).strip('_')

def source_path(base, value):
    return (base / value.replace('\\','/')).resolve()

LOCAL_PATH = re.compile(r'^[A-Za-z]:\\Users\\[^\\]+\\(?:Documents\\)?')

def redact_local_paths(value):
    """Evidence is copied verbatim except the machine-specific prefix of provenance paths
    (`C:\\Users\\<name>\\Downloads\\x.png` -> `<local>\\Downloads\\x.png`): the package must not
    carry one person's profile path, and nothing reads those fields. The source manifests are untouched."""
    if isinstance(value, str):
        return LOCAL_PATH.sub(lambda _: '<local>\\', value)
    if isinstance(value, dict):
        return {k: redact_local_paths(v) for k, v in value.items()}
    if isinstance(value, list):
        return [redact_local_paths(v) for v in value]
    return value

def walk(obj):
    if isinstance(obj, dict):
        yield obj
        for value in obj.values(): yield from walk(value)
    elif isinstance(obj, list):
        for value in obj: yield from walk(value)

class Pipeline:
    def __init__(self, intake, output, version='2026.10.03'):
        self.intake, self.output = intake.resolve(), output.resolve()
        self.version = version
        if self.output.is_relative_to(self.intake):
            raise ValueError('Output must be outside Intake')
        self.stats = read(REPO/'data/reference/stats.json')
        self.aliases = self.build_aliases(self.stats)
        self.display_evidence = None
        self.decisions = None
        self.clause_decisions = None
        self.clause_hits = collections.Counter()
        self.decision_hits = collections.Counter()
        self.display_report = []
        self.curated_display = []
        self.assets = read(REPO/'data/assets.json')
        self.docs = {read(REPO/p)['id']:read(REPO/p) for p in read(REPO/'data/catalogue.json')['content_files']}
        self.identities = read(REPO/'data/intake/identity-map.json')
        self.overrides = read(REPO/'data/intake/conversion-overrides.json')
        self.entries, self.coverage, self.sources = [], [], {}
        self.seq = 0
        self.effect_occurrences=collections.Counter()
        for asset in self.assets['assets']:
            self.copy_media(REPO/'assets'/asset['relative_path'], asset['relative_path'])

    @staticmethod
    def key(label):
        return re.sub(r'[^a-z0-9]', '', label.lower())

    @classmethod
    def build_aliases(cls, stats):
        aliases = {}
        for stat in stats['stats']:
            for label in [stat['display_name'], stat['id'].split(':')[1], *stat.get('aliases',[])]:
                aliases[cls.key(label)] = [stat['id']]
        aliases.update({cls.key(k):v for k,v in {
            'Defense':['stat:physical_defense','stat:strategy_defense'],
            'defenses':['stat:physical_defense','stat:strategy_defense'],
            'Strat/Phys Defense':['stat:physical_defense','stat:strategy_defense'],
            'Physical/Strategy Defense':['stat:physical_defense','stat:strategy_defense'],
            'Strat/Phys Attack':['stat:physical_attack','stat:strategy_attack'],
            's.attack':['stat:s_attack'], 'p.attack':['stat:physical_attack'],
            'avoid injury':['stat:avoid_injury'], 'control resistance':['stat:control_resistance'],
            'final dmg':['stat:final_damage'], 'final dmg reduction':['stat:final_damage_reduction'],
            'decrease enemy CC rate':['stat:control_resistance'],
            'weaken enemy DEF':['stat:ignore_defense'], 'weaken enemy ATK':['stat:weaken_enemy_attack'],
            'Dodge Rate':['stat:dodge_rate'], 'dodge':['stat:dodge_rate'],
            'Strat Def':['stat:strategy_defense'], 'Phys Def':['stat:physical_defense'],
            'Phy/Str. DEF':['stat:physical_defense','stat:strategy_defense'],
            'S.Block damage resistance':['stat:s_block_damage_resistance'],
            'S.Block':['stat:s_block'], 'Seal resistance':['stat:seal_resistance'],
            'Disable resistance':['stat:disable_resistance'],
        }.items()})
        return aliases

    def stat_ids(self, label):
        if label and label.startswith('stat:'):
            if label not in {s['id'] for s in self.stats['stats']}:
                additions={'stat:dodge_rate':'Dodge Rate','stat:s_block_damage_resistance':'S.Block damage resistance',
                           'stat:s_block':'S.Block','stat:seal_resistance':'Seal resistance','stat:disable_resistance':'Disable resistance'}
                if label in additions:
                    self.stats['stats'].append({'id':label,'display_name':additions[label],'kind':'RATE_STAT'})
                else: raise ValueError('Unregistered stat '+label)
            return [label]
        if not label: return []
        ids = self.aliases.get(self.key(label))
        if ids is None: return []
        for ident in ids: self.stat_ids(ident)
        return ids

    def copy_media(self, path, relative):
        if not path.is_file(): raise ValueError('Missing media '+str(path))
        destination = self.output/'assets'/relative
        destination.parent.mkdir(parents=True, exist_ok=True)
        if destination.exists() and digest(destination) != digest(path):
            raise ValueError('Immutable media collision '+relative)
        if not destination.exists(): shutil.copyfile(path, destination)

    def asset(self, path, entity, role):
        # One selected representative per role; never infer duplicate identity from image bytes.
        if any(r['entity_id']==entity and r['role']==role for r in self.assets['entity_assets']): return
        raw = path.read_bytes()
        if raw.startswith(b'\x89PNG'): ext, mime = 'png','image/png'
        elif raw.startswith(b'\xff\xd8\xff'): ext, mime = 'jpg','image/jpeg'
        elif raw.startswith(b'GIF8'): ext, mime = 'gif','image/gif'
        elif raw[:4]==b'RIFF' and raw[8:12]==b'WEBP': ext,mime='webp','image/webp'
        else: raise ValueError('Unsupported image signature '+str(path))
        relative = 'intake/'+hashlib.sha256(raw).hexdigest()+'.'+ext
        ident = 'asset:intake:'+slug(entity)+':'+role.lower()
        self.copy_media(path,relative)
        self.assets['assets'].append({'id':ident,'relative_path':relative,'media_type':mime})
        self.assets['entity_assets'].append({'entity_id':entity,'role':role,'asset_id':ident})

    def effect(self, owner, actions, source, target=None, trigger='ALWAYS'):
        fingerprint=hashlib.sha256(json.dumps([owner,source,target,actions,trigger],sort_keys=True).encode()).hexdigest()[:16]
        self.effect_occurrences[(owner,fingerprint)]+=1
        return {'id':f'effect:intake:{slug(owner)}:{fingerprint}:{self.effect_occurrences[(owner,fingerprint)]}', 'trigger':trigger,
                'resolution_timing':'IMMEDIATE','lifetime':{'type':'WHILE_SOURCE_ACTIVE'},
                'target':target or {'side':'SELF','selection':'ALL'},'conditions':[],
                'actions':actions,'calculation_support':'FULL','source_text':source}

    def modifiers(self, rows, owner, source):
        actions, pending = [], []
        for row in rows:
            label = display_text.row_stat_label(row)
            if not label:
                pending.append(row.get('source_clause_raw',row.get('raw_term',str(row))))
                continue
            value = row.get('value')
            if not isinstance(value,(int,float)): raise ValueError('Missing stat value '+str(row))
            unit = row.get('unit', row.get('source_unit','PERCENT'))
            ids=self.stat_ids(label)
            if not ids:pending.append(row.get('source_clause_raw',label))
            for ident in ids:
                actions.append({'type':'MODIFY_STAT','stat_id':ident,
                                'operation':'ADD_FLAT' if unit=='FLAT' else 'ADD_PERCENT_POINTS',
                                'value':value,'stacking_rule':'ADDITIVE'})
        return ([self.effect(owner,actions,source)] if actions else []), pending

    def note(self, text):
        return {'field':'effects','source':'Intake + user import policy, 2026-10-03',
                'validation':'Source retained; pending mechanics excluded from static totals','note':text}

    def dynamic_mechanic(self, mechanic, owner, source):
        """Convert only explicit, supported contracts. These never contribute static totals."""
        m = mechanic
        kind = m.get('type', m.get('kind'))
        event = m.get('trigger')
        if event not in ('AFTER_SKILL', 'AFTER_ATTACKED', 'AFTER_BEING_ATTACKED'):
            return []
        target = m.get('target', {})
        if target.get('side') not in ('SELF', 'ALLY', 'ENEMY'):
            return []
        allowed = {'side','selection','selector','count','quantity','role','roles_raw','chakra_natures','natures',
                   'include_wearer','self_eligible_if_matching','tie_break','empty_pool'}
        if set(target) - allowed: return []
        if target['side'] == 'ALLY' and not any(isinstance(target.get(k), bool) for k in ('include_wearer','self_eligible_if_matching')):
            return []
        selector = target.get('selection', target.get('selector'))
        selectors = {'ALL':'ALL', 'ALL_ELIGIBLE_ROLES':'ALL', 'RANDOM':'RANDOM',
                     'LOWEST_CURRENT_ABSOLUTE_HP':'LOWEST', 'HIGHEST_CURRENT_ABSOLUTE_HP':'HIGHEST'}
        if selector not in selectors:
            return []
        typed_target = {'side':target['side'], 'selection':selectors[selector]}
        if typed_target['selection'] in ('LOWEST', 'HIGHEST'):
            typed_target.update(ranking_key='CURRENT_HP', tie_break=target.get('tie_break', 'UNKNOWN'),
                                empty_pool=target.get('empty_pool', 'UNKNOWN'))
        if typed_target['selection'] != 'ALL':
            count = target.get('count', target.get('quantity'))
            if not isinstance(count, int) or count < 1: return []
            typed_target['quantity'] = count
        role = target.get('role')
        roles = target.get('roles_raw', [])
        if role: roles = [role]
        role_map = {'SUPPORTER':'SUPPORT', 'SUPPORT':'SUPPORT', 'ASSAULTER':'ASSAULTER', 'VANGUARD':'VANGUARD'}
        if roles:
            if any(str(r).upper() not in role_map for r in roles): return []
            typed_target['roles'] = [role_map[str(r).upper()] for r in roles]
        natures = target.get('chakra_natures', target.get('natures', []))
        if natures: typed_target['natures'] = natures
        for key in ('include_wearer', 'self_eligible_if_matching'):
            if isinstance(target.get(key), bool): typed_target['include_self'] = target[key]
        actions = []
        duration = m.get('duration_rounds')
        if kind == 'MODIFY_STAT':
            ids = self.stat_ids(m.get('stat_id'))
            value = m.get('value')
            if not ids or not isinstance(value, (int, float)): return []
            actions = [{'type':'MODIFY_STAT', 'stat_id':sid, 'operation':'ADD_PERCENT_POINTS',
                        'value':value, 'stacking_rule':'ADDITIVE'} for sid in ids]
        elif kind == 'APPLY_STATUS':
            status = m.get('status_id')
            if status not in {s['id'] for s in self.stats['statuses']} or not isinstance(duration, int) or duration < 1:
                return []
            action = {'type':'APPLY_STATUS', 'status_id':status, 'duration_rounds':duration}
            if isinstance(m.get('magnitude_percent'), (int, float)): action['magnitude'] = m['magnitude_percent']
            if m.get('cannot_be_dispelled') is True: action['removal_policy'] = 'UNDISPELLABLE'
            actions = [action]
        elif kind in ('DAMAGE', 'DEAL_DAMAGE'):
            basis = m.get('damage_base', m.get('basis'))
            damage_type = m.get('damage_type')
            coefficient = m.get('coefficient_percent')
            if basis not in ('PRIMARY_ATTACK', 'PHYSICAL_ATTACK', 'STRATEGY_ATTACK') or damage_type not in ('NORMAL', 'PIERCE') or not isinstance(coefficient, (int, float)):
                return []
            actions = [{'type':'DEAL_DAMAGE', 'basis':basis, 'damage_type':damage_type, 'coefficient':coefficient}]
        elif kind in ('CLEANSE_DEBUFFS', 'DISPEL_BUFFS', 'DISPEL_BUFF'):
            actions = [{'type':'CLEANSE_DEBUFFS' if kind == 'CLEANSE_DEBUFFS' else 'DISPEL_BUFFS'}]
        elif kind == 'HEAL':
            basis = m.get('percent_basis', m.get('basis'))
            coefficient = m.get('coefficient_percent')
            if basis not in ('SOURCE_PRIMARY_ATTACK', 'WEARER_ACTUAL_PRIMARY_ATTACK') or not isinstance(coefficient, (int, float)):
                return []
            actions = [{'type':'HEAL', 'basis':'PRIMARY_ATTACK', 'coefficient':coefficient}]
        if not actions: return []
        probability = m.get('chance_percent', m.get('chance'))
        scope = m.get('chance_scope')
        if probability is not None and (not isinstance(probability, (int, float)) or scope not in ('PER_ACTIVATION', 'PER_TARGET')):
            return []
        trigger = 'ON_SKILL' if event == 'AFTER_SKILL' else 'ON_ATTACKED'
        effect = self.effect(owner, actions, m.get('raw_text', m.get('raw_source_clause', source)), typed_target, trigger)
        effect['resolution_timing'] = 'AFTER_SKILL' if event == 'AFTER_SKILL' else event
        effect['lifetime'] = {'type':'TIMED', 'duration_rounds':duration} if isinstance(duration, int) and duration > 0 else {'type':'INSTANT'}
        effect['calculation_support'] = 'NONE'
        if probability is not None: effect.update(chance=probability, chance_scope=scope)
        return [effect]

    def decided(self, b, owner, count=True):
        """Apply explicit stat decisions (data/intake/stat-resolution-decisions.json) to REVIEW rows."""
        decisions = REPO/'data/intake/stat-resolution-decisions.json'
        if self.decisions is None:
            self.decisions = read(decisions)['decisions'] if decisions.exists() else []
        patched = None
        for i, row in enumerate(b.get('normalized_stats') or []):
            if row.get('normalization_status') not in ('REVIEW','REVIEW_OR_RAW_ONLY'): continue
            for n, d in enumerate(self.decisions):
                if d['definition'] != owner or row.get('source_clause_raw') != d['clause']: continue
                if display_text.numbers(d['clause']) != [float(d['value'])]:
                    raise ValueError('Decision value disagrees with its clause: '+d['clause'])
                patched = patched or copy.deepcopy(b)
                patched['normalized_stats'][i].update(
                    stat_id=d['stat_id'], value=d['value'], unit='PERCENT', additional_trigger='NONE',
                    normalization_status='USER_DECISION_2026_10_04',
                    normalization_evidence={'authority':'USER_CONFIRMED','source':d['source']})
                if count: self.decision_hits[n] += 1
        return patched or b

    def accessory_id(self, d):
        return self.identities.get('source_to_catalogue',{}).get('accessories',{}).get(
            d['entry_id'],'accessory_set:'+slug(d['entry_id'].split(':')[-1]))

    def clause_decisions_for(self, owner, raw, count=True):
        """Explicit label decisions inside non-static clauses (data/intake/display-clause-decisions.json)."""
        if self.clause_decisions is None:
            path = REPO/'data/intake/display-clause-decisions.json'
            self.clause_decisions = read(path)['decisions'] if path.exists() else []
        found = []
        for n, d in enumerate(self.clause_decisions):
            if d['definition'] == owner and d['source_text'] == raw:
                found.append(d)
                if count: self.clause_hits[n] += 1
        return found

    def display(self, b, raw, owner=None):
        """`display_text` = source with evidence-backed labels replaced (see display_text.py)."""
        registry = display_text.Registry(self.stats['stats'], self.stats.get('display_groups', []))
        rows = display_text.manifest_rows(b, self.stat_ids)
        mechanics = sum(len(b.get(k) or []) for k in ('mechanics','effects','other_effects_mechanics'))
        return display_text.normalize_bonus(raw, rows, display_text.mechanic_clauses(b), registry,
                                            self.display_evidence, mechanics, self.clause_decisions_for(owner, raw))

    def display_curated(self):
        """Hand-curated definitions (already in the catalogue) whose bonuses carry no `display_text`:
        derive it from the bonus's own structured contributions, never from a manifest."""
        converted = {e['definition'] for e in self.display_report}
        registry = display_text.Registry(self.stats['stats'], self.stats.get('display_groups', []))
        for ident, doc in sorted(self.docs.items()):
            if doc['kind'] not in ('equipment_set_definition','accessory_set_definition') or ident in converted:
                continue
            area = 'equipment' if doc['kind'].startswith('equipment') else 'accessories'
            for node in [doc, *(doc.get('variants') or [])]:
                scoped = [('set:%d' % b['required_pieces'], b) for b in node.get('set_bonuses') or []]
                scoped += [('pair:'+b['category'], b) for b in node.get('pair_bonuses') or []]
                if node.get('full_set_bonus'): scoped.append(('full', node['full_set_bonus']))
                for scope, b in scoped:
                    if b.get('display_text') or not b.get('source_text'): continue
                    rows = display_text.curated_rows(b['source_text'], b['effects'], registry, self.display_evidence)
                    display, entry = display_text.normalize_bonus(b['source_text'], rows, [], registry, self.display_evidence)
                    b['display_text'] = display
                    self.display_report.append({'definition':ident,'area':area,'origin':'curated','stage':b['stage'],'scope':scope,**entry})

    def collect_display_evidence(self):
        """What all active manifests together say about each label, before any bonus is converted."""
        confirmations = REPO/'data/intake/display-label-confirmations.json'
        evidence = display_text.LabelEvidence.from_file(confirmations)
        for area in ('equipment', 'accessories'):
            for row in read(self.intake/area/'MASTER-INDEX.json')['sets']:
                d = read(source_path(self.intake/area, row['manifest']))
                if area == 'equipment':
                    bonuses = [b for s in d['stages'] for b in s.get('bonuses', s.get('set_bonuses', []))]
                else:
                    snapshots = [s for s in d['snapshots']
                                 if not (d['entry_id'].endswith(':susano') and s['snapshot_id'] == 'SEPTEMBER_UNLABELLED')]
                    bonuses = [b for s in snapshots for b in s['pair_bonuses'] + ([s['full_set_bonus']] if s.get('full_set_bonus') else [])]
                for b in bonuses:
                    if area == 'accessories': b = self.decided(b, self.accessory_id(d), count=False)
                    evidence.add_bonus(display_text.manifest_rows(b, self.stat_ids))
        return evidence

    def bonus(self, b, owner, stage, category=None, area=None):
        b = self.decided(b, owner)
        raw = b.get('raw_english_text','')
        effects,pending = self.modifiers(b.get('static_stats',b.get('normalized_stats',[])),owner,raw)
        display, entry = self.display(b, raw, owner)
        scope = 'pair:'+category if category else 'full' if area == 'accessories' else 'set:%s' % b.get('required_pieces',b.get('required_piece_count'))
        self.display_report.append({'definition':owner,'area':area,'origin':'intake','stage':stage,'scope':scope,**entry})
        result={'stage':stage,'source_text':raw,'display_text':display,'effects':effects}
        if category:
            result.update(category=category,required_slots=PAIRS[category])
        else: result['required_pieces']=b.get('required_pieces',b.get('required_piece_count',8))
        mechanics=b.get('effects',b.get('mechanics',b.get('other_effects_mechanics',[])))
        for mechanic in mechanics:
            effects.extend(self.dynamic_mechanic(mechanic, owner, raw))
        documented = {key:copy.deepcopy(b[key]) for key in ('effects','mechanics','other_effects_mechanics',
                       'normalized_damage','normalized_selector','normalized_trigger','trigger_raw') if key in b}
        if documented: result['documented_mechanics_json'] = json.dumps(documented, ensure_ascii=False)
        # Preserve normalized evidence separately; never attach opaque extensions to static effects.
        dynamic = bool(mechanics or b.get('normalized_damage') or b.get('normalized_selector') or
                       b.get('normalized_trigger') or b.get('trigger_raw'))
        if pending or dynamic:
            text='Pending combat mechanics: '+raw if dynamic else ''
            if pending: text+='\nUnresolved stat mapping: '+'; '.join(pending)
            result['editorial_notes']=[self.note(text)]
        return result

    def register(self, row, manifest_path, d, doc, area):
        manifest = manifest_path.relative_to(self.intake).as_posix()
        evidence = 'evidence/'+area+'/'+slug(doc['id'])+'.json'
        write(self.output/evidence,redact_local_paths(d))
        self.sources[manifest]=digest(manifest_path)
        self.entries.append({'area':area,'source_identity':str(d.get('thread_id',d.get('entry_id',d.get('slug')))),
                             'id':doc['id'],'name':doc['name'],'manifest':manifest,
                             'source_sha256':digest(manifest_path),'evidence':evidence})
        self.docs[doc['id']]=doc

    def equipment(self, row, path, d):
        ident=self.identities.get('source_to_catalogue',{}).get('equipment',{}).get(d['slug'],'equipment_set:'+slug(d['slug']))
        stem=ident.split(':',1)[1]
        variants=[]
        for s in d['stages']:
            stage=s['stage']; vals=[]
            for p in s['piece_stats']:
                vals.append({'piece_id':f'equipment_piece:{stem}_{p["piece_identity"]}',
                             'stats':[{'stat_id':self.stat_ids('stat:'+p['piece_stat'])[0],'value':p['value']}]})
            bonuses=[self.bonus(b,ident,stage,area='equipment') for b in s.get('bonuses',s.get('set_bonuses',[]))]
            if len(vals)!=8 or {b['required_pieces'] for b in bonuses}!={2,4,6}: raise ValueError('Equipment shape '+ident)
            variants.append({'stage':stage,'piece_stats':vals,'set_bonuses':bonuses})
        base=variants[0]; pieces=[]
        for p in d['pieces']:
            kind=p['piece_identity']; pid=f'equipment_piece:{stem}_{kind}'
            piece={'id':pid,'slot':'WEAPON' if kind in ('kunai','shuriken','scroll') else kind.upper(),
                   'stats':next(v['stats'] for v in base['piece_stats'] if v['piece_id']==pid)}
            if kind in ('kunai','shuriken','scroll'):piece['weapon_kind']=kind.upper()
            pieces.append(piece)
            self.asset(source_path(path.parent,p['asset']['path']),pid,'ITEM_IMAGE')
        doc={'schema_version':'0.4','kind':'equipment_set_definition','id':ident,'name':d['set_name'],
             'progression_stage_of_source':base['stage'],'pieces':pieces,'set_bonuses':base['set_bonuses'],
             'variants':variants[1:]}
        self.register(row,path,d,doc,'equipment')

    def accessories(self,row,path,d):
        ident=self.identities.get('source_to_catalogue',{}).get('accessories',{}).get(d['entry_id'],'accessory_set:'+slug(d['entry_id'].split(':')[-1]))
        stem=ident.split(':',1)[1]
        snapshots=copy.deepcopy(d['snapshots'])
        if stem=='susano':
            snapshots=[s for s in snapshots if s['snapshot_id']!='SEPTEMBER_UNLABELLED']
            snapshots[0]['stage_label']='BASE'
        variants=[]
        for s in snapshots:
            stage=s['stage_label']
            if stage not in ('BASE','R1','R2'):raise ValueError('Unconfirmed stage '+ident)
            stats=[]
            for p in d['pieces']:
                record=next(v for v in p['individual_stats_by_snapshot'] if v['snapshot_id']==s['snapshot_id'])
                vals=[{'stat_id':self.stat_ids(v.get('stat_id',v.get('stat')))[0],'value':v['value']} for v in record['stats']]
                stats.append({'piece_id':f'accessory_piece:{stem}_{p["slot"].lower()}','stats':vals})
            pairs=[self.bonus(b,ident,stage,b['attribute_family'],area='accessories') for b in s['pair_bonuses']]
            full=self.bonus(s['full_set_bonus'],ident,stage,area='accessories') if s.get('full_set_bonus') else None
            variants.append({'stage':stage,'piece_stats':stats,'pair_bonuses':pairs,'full_set_bonus':full})
        base=variants[0]; pieces=[]
        for p in d['pieces']:
            pid=f'accessory_piece:{stem}_{p["slot"].lower()}'
            # Slot is a player-facing label. Invented local piece names are not official names.
            pieces.append({'id':pid,'name':p.get('official_observed_item_name') or p['slot'].title(),
                           'slot':p['slot'],'attribute_family':p['attribute_family'],
                           'stats':next(v['stats'] for v in base['piece_stats'] if v['piece_id']==pid)})
            self.asset(source_path(path.parent,p['asset']),pid,'ITEM_IMAGE')
        name=d['source_name']; official=name
        if stem in ('kumogakure_strategy','kumogakure_physical','sarutobi_attack','sarutobi_def'):
            name=name+' · '+d['internal_disambiguator']['value']
        doc={'schema_version':'0.4','kind':'accessory_set_definition','id':ident,'name':name,
             'progression_stage_of_source':base['stage'],'pieces':pieces,'pair_bonuses':base['pair_bonuses'],
             'full_set_bonus':base['full_set_bonus'],'variants':variants[1:]}
        doc['official_name']=official
        if d.get('internal_disambiguator'):doc['variant_disambiguator']=d['internal_disambiguator']['value']
        self.register(row,path,d,doc,'accessories')

    def attributes(self,d):
        override=self.overrides['ninja_cards'].get(str(d['thread_id']))
        if override:
            if digest(self.intake/override['source'])!=override['sha256']:raise ValueError('Card override source changed')
            return override['attributes']
        image=d.get('image_reading',{}); stats=d.get('stats',image.get('base_stats',image.get('English_visible_fields',{})))
        result={}
        for label,out in [('Force','force'),('Chakra','chakra'),('Agility','agility'),('HP','power')]:
            v=stats[label]
            if isinstance(v,list): value,growth=v
            elif isinstance(v,dict):value,growth=v['value'],v.get('growth_rate',v.get('Growth Rate'))
            else:value,growth=v,image['growth_rates'][label]
            if not isinstance(growth,(int,float)):raise ValueError('Missing growth '+d['intake_name'])
            result[out]={'value':value,'growth':growth}
        return result

    def sections(self,path,d):
        for key in ('captured_sections','raw_sections'):
            if d.get(key):
                out=[]
                for s in d[key]:
                    title=s.get('raw_heading',s.get('section',''))
                    kind=s.get('kind') or ('SKILL_AWAKENING' if 'skill awakening' in title.lower() else 'TALENT_AWAKENING' if 'awakening' in title.lower() else 'TALENT' if 'talent' in title.lower() else 'SPECIAL_SKILL')
                    out.append({'kind':kind,'title':title,'text':s['raw_English'],'provenance':s.get('source_message','Intake '+str(d['thread_id']))})
                return out
        rows=d.get('structured_extraction',[])
        out=[]
        for row in rows:
            kind=row.get('section','UNKNOWN');title=row.get('section_title',kind)
            if not out or (out[-1]['kind'],out[-1]['title'])!=(kind,title):
                out.append({'kind':kind,'title':title,'text':'','provenance':row.get('message_link',str(d['thread_id']))})
            out[-1]['text']+=row['raw_English']+'\n'
        if not out:raise ValueError('No readable sections '+d['intake_name'])
        return out

    def static_line(self,text,owner,split=True):
        # Deliberately bounded grammar; unsupported clauses are visible, never guessed.
        if split and re.match(r'^(increases?|decreases?)\b',text,re.I):
            sentences=re.split(r'(?<=[.!?])\s+(?=[A-Z])',text)
            if len(sentences)>1:
                return [e for sentence in sentences for e in self.static_line(sentence,owner)]
            clauses=re.split(r'(?<=%)\s*,\s*(?:and\s+)?|(?<=%)\s+(?:and|but)\s+',text,flags=re.I)
            if len(clauses)>1:
                labels=[s['display_name'] for s in self.stats['stats']]
                labels.extend(a for s in self.stats['stats'] for a in s.get('aliases',[]))
                labels.extend(['defenses','defense','avoid injury','s.attack','p.attack'])
                first=re.search(r'(?<![a-z])('+'|'.join(re.escape(l) for l in sorted(labels,key=len,reverse=True))+r')(?![a-z])',clauses[0],re.I)
                prefix=clauses[0][:first.start()] if first else ''
                if prefix:
                    effects=[]
                    for clause in clauses:
                        if re.match(r'^(increases?|decreases?)\b',clause,re.I): scoped=clause
                        elif re.match(r'^(?:self|(?:all\s+)?all(?:y|ies)|enem(?:y|ies))\b',clause,re.I):
                            scoped=re.match(r'^(increases?|decreases?)\b',prefix,re.I)[0]+' '+clause
                        else: scoped=prefix+clause
                        effects.extend(self.static_line(scoped,owner,False))
                    return effects
        if text.lower().startswith('immune to'):
            actions=[]
            for coefficient,label in re.findall(r'(\d+(?:\.\d+)?)\s*%\s*(control rate|reflect rate|attack reduction)',text,re.I):
                ident={'control rate':'stat:control_resistance','reflect rate':'stat:reflect_resistance','attack reduction':'stat:attack_reduction_resistance'}[label.lower()]
                actions.append({'type':'MODIFY_STAT','stat_id':ident,'operation':'ADD_PERCENT_POINTS','value':float(coefficient),'stacking_rule':'ADDITIVE'})
            return [self.effect(owner,actions,text)] if actions else []
        if not re.match(r'^(increases?|decreases?)\b',text,re.I):return []
        if re.search(r'\b(if|when|after|before|rounds?|turns?|chance|random|lowest|highest|every|per)\b',text,re.I):return []
        lowered=text.lower()
        if len(re.findall(r'\b(?:increases?|decreases?)\b',lowered)) > 1:return []
        if re.search(r'\b(naruto|kushina|jinchuriki|uchiha|male|female|family|konoha)\b',lowered):return []
        prefix=lowered[:re.search(r'\d',lowered).start()] if re.search(r'\d',lowered) else lowered
        side='SELF' if re.match(r'^increases?\s+self\b|^decreases?\s+self\b',lowered) else 'ENEMY' if re.search(r'\benem',lowered) else 'ALLY' if re.search(r'\ball(?:ies|y)\b',lowered) else None
        if side is None:return []
        if re.search(r'except (?!self)|excluding (?!self)',lowered):return []
        sides = set()
        if re.search(r'\bself\b',lowered):sides.add('SELF')
        if re.search(r'\benem(?:y|ies)\b',lowered):sides.add('ENEMY')
        if re.search(r'\ball(?:ies|y)\b',lowered):sides.add('ALLY')
        # "all allies excluding self" is one allied scope, not a second self contribution.
        if side=='ALLY' and re.search(r'except self|excluding self',lowered):sides.discard('SELF')
        if sides - {side}:return []
        target={'side':side,'selection':'ALL'}
        if side=='ALLY':target['include_self']=not bool(re.search(r'except self|excluding self',lowered))
        roles=[code for label,code in [('support','SUPPORT'),('assaulter','ASSAULTER'),('vanguard','VANGUARD')] if label in lowered]
        natures=[n.upper() for n in ('fire','water','earth','wind','thunder') if re.search(r'\b'+n+r'\b',lowered[:100])]
        if roles:target['roles']=roles
        if natures:target['natures']=natures
        if roles and natures and ' or ' in lowered:return []
        aliases=[]
        for label,ids in self.aliases.items():
            if label.startswith('stat') or len(label)<2:continue
            aliases.append((label,ids))
        # Use source labels including spaces, not the collapsed matching keys.
        labels={}
        for stat in self.stats['stats']:
            for label in [stat['display_name'],*stat.get('aliases',[])]:labels[label.lower()]=[stat['id']]
        labels.update({'defenses':['stat:physical_defense','stat:strategy_defense'],'defense':['stat:physical_defense','stat:strategy_defense'],
                       'avoid injury':['stat:avoid_injury'],'control resistance':['stat:control_resistance'],
                       's.attack':['stat:s_attack'],'p.attack':['stat:physical_attack']})
        expression=re.compile(r'(?<![a-z])('+'|'.join(re.escape(l) for l in sorted(labels,key=len,reverse=True))+r')(?![a-z])',re.I)
        actions=[]; pending_attributes=[]
        for chunk in re.split(r',|;',text):
            if re.search(r'\bimmune\b',chunk,re.I):continue
            if re.search(r'\bresistance\s+to\b|\b(?:p\.def|s\.def|defense)\s+shield\b',chunk,re.I):continue
            matches=list(expression.finditer(chunk))
            numbers=re.findall(r'(-?\d+(?:\.\d+)?)\s*%',chunk)
            if len(numbers)==1:
                value=float(numbers[0])
                if matches and all(m.group().lower() in ('force','chakra','agility','hp') for m in matches):
                    for label in pending_attributes:
                        actions.append({'type':'MODIFY_STAT','stat_id':labels[label][0],'operation':'ADD_PERCENT_POINTS','value':-value if lowered.startswith('decrease') else value,'stacking_rule':'ADDITIVE'})
                pending_attributes=[]
            elif not numbers and matches and all(m.group().lower() in ('force','chakra','agility','hp') for m in matches):
                pending_attributes.extend(m.group().lower() for m in matches);continue
            else:pending_attributes=[];continue
            for m in matches:
                for ident in labels[m.group().lower()]:
                    actions.append({'type':'MODIFY_STAT','stat_id':ident,'operation':'ADD_PERCENT_POINTS',
                                    'value':-value if lowered.startswith('decrease') else value,'stacking_rule':'ADDITIVE',
                                    **({'cap_policy':'CAN_EXCEED_CAP'} if 'exceed cap' in chunk.lower() else {})})
        if not actions:return []
        return [self.effect(owner,actions,text,target)]

    def ninja(self,row,path,d):
        tid=str(d['thread_id']); ident=self.identities.get('source_to_catalogue',{}).get('ninjas',{}).get(tid,self.identities['ninja_threads'].get(tid,'ninja:source_'+tid))
        release = self.release_date(row, d)
        attrs=self.attributes(d)
        if ident in self.docs:
            old=self.docs[ident]
            if old['base_attributes']!=attrs:raise ValueError('Identity attribute conflict '+ident)
            old.update(release)
            self.register(row,path,d,old,'ninjas');return
        image=d.get('image_reading',{}); info=d.get('base_information',image.get('English_visible_fields',image))
        combat=info.get('Type',info.get('type',''))
        combat={'taijutsu':'TAIJUTSU','genjutsu':'GENJUTSU','ninjutsu':'NINJUTSU','greatjutsu':'NINJUTSU','great jutsu':'NINJUTSU'}.get(combat.lower())
        combat=self.overrides['ninja_cards'].get(tid,{}).get('combat_type',combat)
        sections=self.sections(path,d); talents=[];skills=[];aws=[];normal=None
        expanded=[]
        for s in sections:
            if s['kind']=='AWAKENING':
                parts=re.split(r'(?=Talent Awakening\s*\d)',s['text'],flags=re.I)
                for part in parts:
                    if part.strip():expanded.append({**s,'kind':'TALENT_AWAKENING','title':part.strip().splitlines()[0],'text':part})
            else:expanded.append(s)
        sections=expanded
        for s in sections:
            effects=[]
            if s['kind']=='TALENT' or s['kind']=='TALENT_AWAKENING':
                for line in s['text'].splitlines():
                    converted=line
                    if s['kind']=='TALENT_AWAKENING':
                        converted=re.sub(r'(?:from\s+)?(\d+(?:\.\d+)?)\s*%\s*→\s*(\d+(?:\.\d+)?)\s*%',
                                         lambda m:f'{float(m[2])-float(m[1]):g}%',line,flags=re.I)
                    parsed=self.static_line(converted,ident)
                    for effect in parsed:effect['source_text']=line
                    effects.extend(parsed)
            original={'text':s['text'].strip(),'language':'en','provenance':s['provenance']}
            note='Known permanent stat contributions are structured. Combat mechanics remain documented in the original text and are not simulated.'
            title=s['title']
            if s['kind']=='TALENT' and title in ('Talent','Talent / Passive'):title=d.get('talent_name',title)
            if s['kind'] in ('SKILL','SPECIAL_SKILL') and title=='Skill':title=d.get('skill_name',title)
            ability={'name':title,'original_text':original,'effects':effects,'source_text':note}
            evidence = [r for r in d.get('structured_extraction', [])
                        if r.get('raw_English', '').strip() in s['text'] and r.get('normalized_mechanics')]
            if evidence: ability['documented_mechanics_json'] = json.dumps(evidence, ensure_ascii=False)
            if s['kind']=='TALENT':talents.append(ability)
            elif s['kind']=='TALENT_AWAKENING':
                match=re.search(r'awakening\s*(\d+)',s['title'],re.I)
                stage='AW'+(match.group(1) if match else str(len(aws)+1))
                replacement=bool(re.search(r'(level|lvl)\s*2.*replace.*(level|lvl)\s*1',s['text'],re.I))
                group=f'group:{slug(ident)}:aw1' if replacement else f'group:{slug(ident)}:{stage.lower()}'
                aws.append({'stage':stage,'name':s['title'],'original_text':original,'source_text':note,
                            'operations':[{'type':'REPLACE_EFFECT_GROUP' if replacement else 'ADD_EFFECT_GROUP','group_id':group,'effects':effects}]})
            elif s['kind']=='SKILL_AWAKENING':
                if not skills:raise ValueError('Skill awakening precedes skill '+ident)
                match=re.search(r'awakening\s*(\d+)',s['title'],re.I)
                skills[-1].setdefault('awakenings',[]).append({'stage':'AW'+(match.group(1) if match else '1'),
                    'original_text':original,'source_text':'Skill patch retained; combat execution pending.',
                    'operations':[{'type':'PATCH_SKILL','source_text':s['text']}]})
            elif s['kind'] in ('STATUS_DETAIL','SOURCE_STATUS_DEFINITION'):
                # Contextual source definitions are explanatory prose, not another ability.
                recipient=skills[-1] if skills else talents[-1]
                recipient['original_text']['text']+='\n\n'+s['text'].strip()
            else:
                ability['id']=f'skill:{slug(ident)}:{len(skills)+1}'
                # The source's "Normal Skill" is not evidence of a basic Normal Attack.
                # Keep that exact source distinction rather than invent ON_NORMAL_ATTACK.
                skills.append(ability)
            self.coverage.append({'id':ident,'section':s['kind'],'title':s['title'],
                                  'static_effects':len(effects),'source_retained':True,
                                  'permanent_stat_clauses_pending':[line for line in s['text'].splitlines()
                                      if s['kind'] in ('TALENT','TALENT_AWAKENING') and re.match(r'^(increases?|decreases?)\b',line,re.I)
                                      and (not any(e['source_text']==line for e in effects)
                                           or re.search(r'\bresistance\s+to\b|\b(?:p\.def|s\.def|defense)\s+shield\b',line,re.I))]})
        if not talents:raise ValueError('Missing talent '+ident)
        talent=talents[0]
        for other in talents[1:]:
            talent['effects'].extend(other['effects']);talent['original_text']['text']+='\n\n'+other['original_text']['text']
        # Unknowns are player-visible notes, separate from executable effect extensions.
        talent['source_text']+=' Normal attack details may be unavailable. Ranked ties and unmodelled combat interactions remain unknown.'
        doc={'schema_version':'0.3','kind':'ninja_definition','id':ident,'name':d['intake_name'],
             'role':{'Supporter':'SUPPORT','Assaulter':'ASSAULTER','Vanguard':'VANGUARD'}[d['role']],
             'combat_type':combat,'base_attributes':attrs,'talent':talent,'skills':skills,'talent_awakenings':aws}
        contextual=[line for c in self.coverage if c['id']==ident for line in c['permanent_stat_clauses_pending']]
        if contextual:
            doc['editorial_notes']=[self.note('These source clauses require additional representation. Their supported contributions are structured; remaining target/stat semantics stay documented and are excluded from static totals: '+ '\n'.join(contextual))]
        bio=info.get('raw_English_description',image.get('bio',image.get('raw_English_visible_biography')))
        if bio:doc['biography']=bio
        doc['catalogue_identity']={'namespace':'discord-role-thread','key':tid}
        doc.update(release)
        rating=info.get('Rating',info.get('rating'))
        if rating:doc['rating']=rating
        portrait=d['portrait'];self.asset(source_path(path.parent,portrait.get('relative_path',portrait.get('relativePath'))),ident,'PORTRAIT')
        candidates=d['source_assets']
        card=next((a for a in candidates if a.get('relative_path')==info.get('source_asset',info.get('source_relative_path'))),None)
        if not card:card=next((a for a in candidates if a.get('format')=='PNG'),None)
        if card:self.asset(source_path(path.parent,card['relative_path']),ident,'STATS_CARD')
        animation=next((a for a in candidates if a.get('format')=='GIF' and 'idle' not in a.get('purpose','')),None)
        if animation:self.asset(source_path(path.parent,animation['relative_path']),ident,'SKILL_PREVIEW')
        self.register(row,path,d,doc,'ninjas')

    @staticmethod
    def release_date(row, manifest):
        result = {}
        for field, limit in [('release_year', 9999), ('release_month', 12)]:
            value = row.get(field)
            if type(value) is not int or not 1 <= value <= limit:
                raise ValueError('Invalid documented '+field)
            if manifest.get(field) != value:
                raise ValueError('Release date disagrees between index and manifest: '+field)
            result[field] = value
        return result

    def run(self):
        existing_ids = set(self.docs)
        self.display_evidence = self.collect_display_evidence()
        for area, method, key in [('equipment',self.equipment,'sets'),('accessories',self.accessories,'sets'),('ninjas',self.ninja,'releases')]:
            indexpath=self.intake/area/'MASTER-INDEX.json';self.sources[indexpath.relative_to(self.intake).as_posix()]=digest(indexpath)
            for row in read(indexpath)[key]:
                path=source_path(self.intake/area,row['manifest']);d=read(path)
                reviewed = self.identities.get('verified_source_sha256', {}).get(path.relative_to(self.intake).as_posix())
                if reviewed and digest(path) != reviewed:
                    raise ValueError('Curated overlap source changed; review the mapping before conversion: '+str(path))
                # Verified existing overlap uses the curated, richer application definition.
                existing=self.identities.get(area,{}).get(d.get('entry_id',d.get('slug')))
                if existing:
                    if area in ('equipment','accessories'): self.curated_display.append(existing)
                    self.register(row,path,d,self.docs[existing],area)
                else:method(row,path,d)
        for n, d in enumerate(self.decisions or []):
            if self.decision_hits[n] != d['rows']:
                raise ValueError('Stat decision matched %d rows, expected %d: %s' % (self.decision_hits[n], d['rows'], d['clause']))
        for n, d in enumerate(self.clause_decisions or []):
            if self.clause_hits[n] != 1:
                raise ValueError('Display clause decision matched %d bonuses, expected 1: %s' % (self.clause_hits[n], d['from']))
        self.display_curated()
        files=[]
        for ident,doc in sorted(self.docs.items()):
            relative='content/'+slug(ident)+'.json';write(self.output/relative,doc);files.append(relative)
        # Definitions that no bonus was derived for keep their hand-written display_text.
        converted={e['definition'] for e in self.display_report}
        untouched=sorted(i for i,d in self.docs.items() if d['kind'] in ('equipment_set_definition','accessory_set_definition') and i not in converted)
        write(self.output/'display-normalization.json',display_text.report(self.display_report,untouched))
        write(self.output/'stats.json',self.stats);write(self.output/'assets.json',self.assets)
        write(self.output/'catalogue.json',{'schema_version':'0.1','pack_id':'unlimited-ninja-intake',
                                          'pack_version':self.version,'content_files':files,'stats_file':'stats.json','assets_file':'assets.json'})
        # Six balanced mixed review batches, contiguous within each source index.
        batches=[{'batch':i+1,'entries':[]} for i in range(6)]
        for area in ('ninjas','accessories','equipment'):
            entries=[e for e in self.entries if e['area']==area]
            q,r=divmod(len(entries),6);start=0
            for i in range(6):
                size=q+(i<r);batches[i]['entries'].extend(entries[start:start+size]);start+=size
        ids = existing_ids.copy()
        file_by_id = {ident:'content/'+slug(ident)+'.json' for ident in self.docs}
        for batch in batches:
            ids.update(e['id'] for e in batch['entries'])
            entities = set()
            for ident in ids:
                doc = self.docs[ident]
                entities.add(ident)
                entities.update(p['id'] for p in doc.get('pieces', []))
            links = [r for r in self.assets['entity_assets'] if r['entity_id'] in entities]
            asset_ids = {r['asset_id'] for r in links}
            asset_file = f'batch-{batch["batch"]:02}-assets.json'
            write(self.output/asset_file, {'schema_version':'0.1', 'entity_assets':links,
                  'assets':[a for a in self.assets['assets'] if a['id'] in asset_ids]})
            manifest = f'batch-{batch["batch"]:02}.json'
            write(self.output/manifest, {'schema_version':'0.1','pack_id':'unlimited-ninja-intake',
                  'pack_version':self.version if batch['batch']==6 else f'{self.version}-batch-{batch["batch"]}',
                  'content_files':[file_by_id[i] for i in sorted(ids)],'stats_file':'stats.json','assets_file':asset_file})
            batch.update(manifest=manifest, cumulative_definitions=len(ids))
        write(self.output/'report.json',{'definitions':len(self.docs),'intake_definitions':len(self.entries),
                                        'by_kind':dict(collections.Counter(d['kind'] for d in self.docs.values())),
                                        'batches':batches,'coverage':self.coverage,'sources':self.sources,
                                        'policy':'Preserve original sources; static-first; unknown combat explicitly pending; immutable Intake.'})
        # Fail if a concurrent source writer changed an index or manifest during conversion.
        for file,sha in self.sources.items():
            if digest(self.intake/file)!=sha:raise ValueError('Intake changed during conversion: '+file)
        write(self.output/'integrity.json',{'files':{p.relative_to(self.output).as_posix():digest(p)
              for p in sorted(self.output.rglob('*')) if p.is_file() and p.name!='integrity.json'}})
        print(json.dumps({'definitions':len(self.docs),'assets':len(self.assets['assets']),
                          'batches':[dict(collections.Counter(e['area'] for e in b['entries'])) for b in batches]}))

def main():
    parser=argparse.ArgumentParser();parser.add_argument('--intake',type=Path,required=True);parser.add_argument('--output',type=Path,required=True)
    parser.add_argument('--version',default='2026.10.03')
    args=parser.parse_args();Pipeline(args.intake,args.output,args.version).run()

if __name__=='__main__':main()
