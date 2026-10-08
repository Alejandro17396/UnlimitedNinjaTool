"""Import declarative CC occurrences from preserved skills and reconciled Intake evidence.

This is a bounded source-language adapter, not a runtime parser or battle evaluator.
Repeated documentary representations are evidence for one source occurrence. Two actual
occurrences (Hotaru) remain two attempts. Unsupported application wording fails closed.
"""
import collections
import copy
import hashlib
import json
import re
from pathlib import Path

import ninja_semantics

REPO = Path(__file__).resolve().parents[1]
DECISIONS_PATH = 'data/intake/cc-semantic-decisions.json'


def read(path):
    return json.loads(path.read_text(encoding='utf8'))


def cc_statuses(stats):
    return {s['id']: s for s in stats['statuses']
            if any(m.get('category') == 'CC' for m in s['mechanics'])}


def lexicon(stats):
    labels = {}
    for identity, status in cc_statuses(stats).items():
        for label in [status['display_name'], *status['aliases']]:
            labels[label.lower()] = identity
    for label, identity in {'charms': 'charm', 'charmed': 'charm', 'seals': 'seal',
                            'sealed': 'seal', 'freezes': 'freeze', 'frozen': 'freeze',
                            'blinds': 'blind', 'blinded': 'blind', 'imprisons': 'imprison',
                            'imprisoned': 'imprison'}.items():
        if 'status:'+identity in cc_statuses(stats):
            labels[label] = 'status:'+identity
    pattern = re.compile(r'(?<![\w-])('+ '|'.join(re.escape(x) for x in sorted(labels, key=lambda x: (-len(x), x))) +r')(?![\w-])', re.I)
    return labels, pattern


def evidence(source, locator, confirmed=False):
    return {'source': source, 'locator': locator,
            'knowledge': 'USER_CONFIRMED' if confirmed else 'SOURCE_DOCUMENTED'}


def rule(identity):
    return evidence(DECISIONS_PATH, '/rules/'+identity, True)


def documentary_rows(manifest, skill):
    """Keep pointers, rather than copy normalized documentation into effects."""
    result = []
    def rows_at(value, pointer):
        if isinstance(value, dict):
            if 'raw_English' in value:
                yield pointer, value
            else:
                for key, child in value.items():
                    yield from rows_at(child, pointer+'/'+str(key).replace('~','~0').replace('/','~1'))
        elif isinstance(value, list):
            for index, child in enumerate(value):
                yield from rows_at(child, pointer+'/'+str(index))
    for field in ('structured_extraction', 'normalized_notes'):
        for index, row in rows_at(manifest.get(field, []), ''):
            if row.get('raw_English', '').strip() in skill['original_text']['text']:
                result.append((field, index, row))
    if skill.get('documented_mechanics_json'):
        for index, row in rows_at(json.loads(skill['documented_mechanics_json']), ''):
            result.append(('documented_mechanics_json', index, row))
    return result


def variant_for(skill, clause, rows, position, manifest):
    # Embedded Normal/Special blocks (Roshi) are authoritative for their own clauses.
    headings = list(re.finditer(r'(?im)^\s*(Normal|Special)[ _]Skill\s*$', skill['original_text']['text'][:position]))
    if headings:
        return headings[-1][1].upper()
    for section in manifest.get('captured_sections', manifest.get('raw_sections', [])):
        if clause in section.get('raw_English', '') and section.get('kind') in ('NORMAL_SKILL', 'SPECIAL_SKILL'):
            return section['kind'].split('_')[0]
    structure = manifest.get('skill_structure', {})
    for section in structure.get('sections', []):
        if section.get('name') == skill['name'] and section.get('kind') in ('NORMAL_SKILL', 'SPECIAL_SKILL'):
            return section['kind'].split('_')[0]
    for label in ('normal_skill', 'special_skill'):
        value = structure.get(label)
        if isinstance(value, dict) and value.get('name') in (skill['name'], skill['original_text']['text'].splitlines()[0]):
            return label.split('_')[0].upper()
    values = {row.get('section') for _, _, row in rows if row.get('raw_English', '').strip() == clause}
    if 'NORMAL_SKILL' in values:
        return 'NORMAL'
    if 'SPECIAL_SKILL' in values:
        return 'SPECIAL'
    label = skill['name'].strip().upper().replace(' ', '_')
    if label in ('NORMAL_SKILL', 'SPECIAL_SKILL'):
        return label.split('_')[0]
    return 'PUBLISHED_UNSPECIFIED'


def structured_components(rows, clause, identity, statuses):
    rates, durations, globals_, independent = set(), set(), False, False
    for _, _, row in rows:
        if row.get('raw_English', '').strip() != clause:
            continue
        apps = row.get('CC_applications', [])
        if isinstance(apps, dict):
            independent |= apps.get('logical_grouping') == 'ALL_THREE_ALWAYS_ATTEMPTED'
            apps = apps.get('applications', [])
        for component in [*apps, *row.get('normalized_mechanics', [])]:
            label = component.get('application_identity') or component.get('status') or component.get('identity')
            matches = label == identity or any(label and str(label).lower() == name.lower()
                          for name in [statuses[identity]['display_name'], *statuses[identity]['aliases']])
            if not matches:
                continue
            if isinstance(component.get('base_application_chance_percent'), (int, float)):
                rates.add(component['base_application_chance_percent'])
            if isinstance(component.get('duration_rounds'), int):
                durations.add(component['duration_rounds'])
            globals_ |= any(component.get(k) == 'ALL_ENEMIES' for k in ('target','target_selector','eligible_selection'))
            globals_ |= component.get('targets', {}).get('selector') == 'ALL_ENEMIES'
        normalized_duration = row.get('duration_normalized', {}).get('rounds')
        if normalized_duration:
            durations.add(normalized_duration)
    if len(rates) > 1 or len(durations) > 1:
        raise ValueError('Contradictory CC documentation: '+clause+' / '+identity)
    return next(iter(rates), None), next(iter(durations), None), globals_, independent


def segment_for(clause, match):
    """A completed duration ends a target/rate clause, even on a shared source line."""
    before = list(re.finditer(r'for\s+\d+\s+rounds?', clause[:match.start()], re.I))
    start = before[-1].end() if before else 0
    following = re.search(r'for\s+\d+\s+rounds?', clause[match.end():], re.I)
    end = match.end()+following.end() if following else len(clause)
    return clause[start:end], match.start()-start, match.end()-start


def literal_rate(segment, start, end, pattern):
    after = re.match(r'\s*(?:state\s*)?with\s+(\d+(?:\.\d+)?)%\s*(?:rate|chance)', segment[end:], re.I)
    if after:
        return float(after[1])
    candidates = list(re.finditer(r'(\d+(?:\.\d+)?)%\s*(?:rate|chance)\s*(?:to\s*)?', segment[:start], re.I))
    if not candidates:
        return None
    candidate = candidates[-1]
    intervening = pattern.sub('', segment[candidate.end():start])
    # Only CC lists and selector grammar can inherit a rate. Incinerate and penetration
    # coefficients on Animal Path's line cannot become Wind Bound/Freeze base points.
    intervening = re.sub(r'\b(?:make|all|enem(?:y|ies)|enter|state|and|or|male|female|ninjas?|random|another|highest|lowest|hp|current|vanguards?|assaulters?|supporters?|fire|water|earth|wind|thunder|chakra)\b|[\d\s,.:/]', '', intervening, flags=re.I)
    return float(candidate[1]) if not intervening else None


def selector(segment, start, end, pattern):
    # Recipient nouns only; remove state names before recognizing chakra/role qualifiers.
    clean = pattern.sub('', segment)
    target = {'side': 'ENEMY', 'selection': 'ALL'}
    rank = re.search(r'\b(highest|lowest)\s+(?:current\s+)?hp\b', clean, re.I)
    if rank:
        target.update(selection='HIGHEST' if rank[1].lower() == 'highest' else 'LOWEST',
                      quantity=1, ranking_key='CURRENT_HP')
    else:
        random = re.search(r'(?:(\d+|a|one)\s+)?random\s+enem(?:y|ies)', clean, re.I)
        if random:
            count = int(random[1]) if random[1] and random[1].isdigit() else 1
            target.update(selection='RANDOM', quantity=count)
    roles = list(dict.fromkeys(ninja_semantics.ROLES[m[1].lower()] for m in re.finditer(r'\b(vanguard|assaulter|supporter)s?\b', clean, re.I)))
    if roles:
        target['roles'] = roles
    genders = [m[1].upper() for m in re.finditer(r'\b(male|female)\b', clean, re.I)]
    if genders:
        target['genders'] = list(dict.fromkeys(genders))
    if re.search(r'\bchakra\b', clean, re.I):
        natures = [value for label, value in ninja_semantics.NATURES.items() if re.search(r'\b'+label+r'\b', clean, re.I)]
        if natures:
            target['natures'] = list(dict.fromkeys(natures))
    return target


def migrate_skill(owner, skill, manifest, stats, evidence_path, decisions=None):
    decisions = decisions or read(REPO/DECISIONS_PATH)
    statuses = cc_statuses(stats)
    labels, pattern = lexicon(stats)
    rows = documentary_rows(manifest, skill)
    result, groups, occurrences = [], [], collections.Counter()
    text = skill.get('original_text', {}).get('text', '')
    charm_properties = re.search(r'Uncleansable chaos effect.*?(\d+(?:\.\d+)?)%.*', text, re.I)
    position = 0
    for raw in text.splitlines(keepends=True):
        clause = raw.strip()
        offset, position = position, position+len(raw)
        matches = list(pattern.finditer(clause))
        if not matches or not re.search(r'\benem(?:y|ies)\b', clause, re.I):
            continue
        if re.match(r'^(?:immune|uncleansable|prevents?|decreases?|increases?|dispels?|removes?)\b', clause, re.I):
            continue
        if not re.search(r'\b(?:enter(?:s)?|appl(?:y|ies)|charms?|seals?|freezes?|blinds?|imprisons?)\b|%\s*(?:rate|chance)\s+to\b', clause, re.I):
            continue
        occurrences[clause] += 1
        variant = variant_for(skill, clause, rows, offset, manifest)
        key = hashlib.sha256(json.dumps([owner, skill['id'], clause, variant, occurrences[clause]], ensure_ascii=False).encode()).hexdigest()[:20]
        override = next((d for d in decisions['clause_decisions'] if d['clause'] == clause), {})
        clause_effects, per_state = [], collections.Counter()
        independent = False
        for match in matches:
            identity = labels[match[0].lower()]
            per_state[identity] += 1
            effect_id = 'effect:cc:'+key+':'+identity.split(':')[1]+':'+str(per_state[identity])
            segment, start, end = segment_for(clause, match)
            base, duration, global_target, all_independent = structured_components(rows, clause, identity, statuses)
            independent |= all_independent
            parsed_rate = literal_rate(segment, start, end, pattern)
            if base is not None and parsed_rate is not None and base != parsed_rate and not override:
                raise ValueError('CC rate contradicts preserved text: '+clause)
            base = base if base is not None else parsed_rate
            explicit_duration = re.search(r'for\s+(\d+)\s+rounds?', segment, re.I)
            if explicit_duration:
                if duration is not None and duration != int(explicit_duration[1]):
                    raise ValueError('CC duration contradicts preserved text: '+clause)
                duration = int(explicit_duration[1])
            if duration is None:
                raise ValueError('CC duration needs documented clarification: '+clause)
            target = selector(segment, start, end, pattern)
            if global_target or (override.get('alternatives_target') and identity != 'status:charm'):
                target = {'side': 'ENEMY', 'selection': 'ALL'}
            content_path = 'content/'+owner.replace(':', '_')+'.json'
            refs = [evidence(content_path, 'skill='+skill['id']+';text_offset='+str(offset))]
            for field, index, row in rows:
                if row.get('raw_English', '').strip() == clause:
                    source = content_path if field == 'documented_mechanics_json' else evidence_path
                    locator = 'skill='+skill['id']+';' + field+str(index) if field == 'documented_mechanics_json' else '/'+field+str(index)
                    refs.append(evidence(source, locator))
            # General AND/OR and external protection rules are explicit evidence.
            refs.extend([rule('U-CC-02'), rule('U-CC-07')])
            if override:
                refs.append(rule(override['rule']))
            mode = {'type': 'RATE_BASED', 'base_points': base} if base is not None else {'type': 'DIRECT'}
            if re.search(r'\b(?:may|might|possibly|unknown)\b', segment, re.I):
                mode = {'type': 'UNKNOWN', 'reason': 'Source does not confirm the application mechanism'}
            if base is None:
                refs.append(rule('U-CC-01'))
            descriptor = {'application': mode, 'attempt_scope': 'PER_TARGET_PER_STATUS_INDEPENDENT',
                          'variant': variant, 'stage_origin': 'BASE', 'evidence': refs}
            effect = {'id': effect_id, 'trigger': 'ON_SKILL', 'resolution_timing': 'IMMEDIATE',
                      'lifetime': {'type': 'TIMED', 'duration_rounds': duration},
                      'target': target, 'conditions': [],
                      'actions': [{'type': 'APPLY_STATUS', 'status_id': identity, 'duration_rounds': duration}],
                      'calculation_support': 'PARTIAL', 'source_text': clause, 'cc_attempt': descriptor}
            if target['selection'] in ('HIGHEST', 'LOWEST'):
                descriptor['target_context'] = {'selection_timing': 'AFTER_SKILL_DAMAGE', 'tie_policy': 'UNKNOWN'}
                refs.append(rule('U-CC-05'))
            if identity == 'status:charm' and charm_properties:
                descriptor['source_properties'] = [{'stat_id': stat, 'value': float(charm_properties[1])}
                    for stat in ('stat:final_damage', 'stat:damage_rate')]
                refs.append(evidence(content_path, 'skill='+skill['id']+';status_detail=Charm'))
            if override.get('second_direct_proc') is not None:
                descriptor['application'] = {'type': 'DIRECT'}
                effect['target'] = {'side': 'ENEMY', 'selection': 'RANDOM', 'quantity': 1}
                if clause_effects:
                    effect.update(chance=override['second_direct_proc'], chance_scope='PER_ACTIVATION')
                    descriptor['target_context'] = {'exclude_selected_by': clause_effects[0]['id']}
            clause_effects.append(effect)
        if not independent:
            for index in range(len(matches)-1):
                between = clause[matches[index].end():matches[index+1].start()]
                if not re.fullmatch(r'\s*(?:state\s*)?or\s*', between, re.I):
                    continue
                group_id = 'cc-choice:'+key+':'+str(index+1)
                alternatives = [{'id': clause_effects[i]['id'].split('effect:cc:')[1], 'weight': 50}
                                for i in (index, index+1)]
                for i, alternative in zip((index, index+1), alternatives):
                    if 'choice' in clause_effects[i]['cc_attempt']:
                        raise ValueError('Overlapping OR group requires clarification: '+clause)
                    clause_effects[i]['cc_attempt']['choice'] = {'group_id': group_id, 'alternative_id': alternative['id']}
                groups.append({'id': group_id, 'scope': 'PER_ACTIVATION', 'relation': 'INDEPENDENT',
                               'alternatives': alternatives, 'evidence': [*clause_effects[index]['cc_attempt']['evidence']]})
        result.extend(clause_effects)
    # Migrate only CC actions. Never remove a whole mixed effect containing non-CC actions.
    if not result:
        return []  # Older skills without documentary clauses remain readable as legacy UNKNOWN.
    existing_identities = {a['status_id'] for e in skill['effects'] for a in e['actions']
                           if a['type'] == 'APPLY_STATUS' and a.get('status_id') in statuses}
    if existing_identities - {e['actions'][0]['status_id'] for e in result}:
        raise ValueError('Structured CC lacks a preserved application clause: '+skill['id'])
    retained = []
    for old in skill['effects']:
        actions = [a for a in old['actions'] if not (a['type'] == 'APPLY_STATUS' and a.get('status_id') in statuses)]
        if actions:
            effect = copy.deepcopy(old)
            effect['actions'] = actions
            effect.pop('cc_attempt', None)
            retained.append(effect)
    skill['effects'] = retained+result
    if groups:
        skill['cc_choice_groups'] = groups
    else:
        skill.pop('cc_choice_groups', None)
    return result


def migrate_ninja(doc, manifest, stats, evidence_path):
    for skill in [*doc['skills'], *([doc['normal_attack']] if doc.get('normal_attack') else [])]:
        migrate_skill(doc['id'], skill, manifest, stats, evidence_path)


def inventory(docs, stats):
    applications, skills, groups = [], 0, 0
    for doc in sorted(docs, key=lambda d: d['id']):
        for skill in doc['skills']+([doc['normal_attack']] if doc.get('normal_attack') else []):
            cc = [e for e in skill['effects'] if e.get('cc_attempt')]
            skills += bool(cc)
            groups += len(skill.get('cc_choice_groups', []))
            for effect in cc:
                status = cc_statuses(stats)[effect['actions'][0]['status_id']]
                applications.append({'ninja_id': doc['id'], 'ninja': doc['name'], 'skill_id': skill['id'],
                    'skill': skill['name'], 'effect_id': effect['id'], 'status_id': status['id'],
                    'control_function': status['control_function'], 'removal_policy': status['removal_policy'],
                    'duration_rounds': effect['actions'][0]['duration_rounds'], 'target': effect['target'],
                    'conditions': effect['conditions'], 'proc': effect.get('chance'),
                    'proc_scope': effect.get('chance_scope'), **effect['cc_attempt']})
    return {'ninjas': len(docs), 'source_skills': sum(len(d['skills']) for d in docs),
            'legacy_normal_attacks': sum(bool(d.get('normal_attack')) for d in docs),
            'skills_with_cc': skills, 'applications': len(applications),
            'modes': dict(collections.Counter(a['application']['type'] for a in applications)),
            'choice_groups': groups, 'cc_identities': len(cc_statuses(stats)), 'records': applications}
