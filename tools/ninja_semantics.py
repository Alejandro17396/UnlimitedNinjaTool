"""Permanent Ninja clauses: bind recipients before recognizing stat labels.

The source is evidence, never rewritten. Unsupported clauses are returned explicitly.
Confirmed cleanse events and penetration components have separate declarative parsers;
no combat simulation or coefficients absent from the source are inferred.
"""
import json
import re
import ninja_selectors

_ATTRIBUTE = r'(?:agility|force|chakra|hp|power)\b'
_OPENING_GROUP = re.compile(
    rf'^increases?\s+self\s+(?P<group>{_ATTRIBUTE}(?:(?:,\s*(?:and\s+)?|\s+and\s+){_ATTRIBUTE})+)'
    r'(?:\s*(?:\((?P<parenthesized>\d+(?:\.\d+)?)%\)|by\s+(?P<by>\d+(?:\.\d+)?)%|by percentage))?'
    r'(?=\s*(?:[,.;]|$))', re.I)


def interpret_opening_attributes(talent):
    """Apply the confirmed HP alias only to the first attribute group of a BASE talent."""
    lines = [s.strip() for s in (talent.get('original_text') or {}).get('text', '').splitlines()
             if s.strip()]
    # Intake may put the talent title on the first line. Never scan later passive clauses.
    if lines and (lines[0] == talent['name'] or
                  lines[0].lower() in ('talent', '[talent]') or
                  (talent['name'].upper() == 'TALENT' and
                   re.fullmatch(r"[A-Z][\w'’-]*(?: (?:[A-Z][\w'’-]*|of|the|and|at))*", lines[0])) or
                  lines[0].lower().startswith('talent:')):
        lines = lines[1:]
    match = _OPENING_GROUP.match(lines[0]) if lines else None
    if not match:
        return
    names = re.findall(_ATTRIBUTE, match['group'].lower())
    if 'hp' not in names or not set(names).intersection(('agility', 'force', 'chakra')):
        return
    corrected = ['power' if name == 'hp' else name for name in names]
    number = match['parenthesized'] or match['by']
    if number is None:
        talent['unquantified_self_attributes'] = ['stat:' + name for name in corrected]
    else:
        # Resolve only the leading occurrences. Some curated talents store one action per effect.
        actions = [a for e in talent['effects'] if e['trigger'] == 'ALWAYS'
                   and e['target']['side'] == 'SELF' and not e.get('conditions')
                   and (not e.get('source_text') or lines[0] in e['source_text'])
                   for a in e['actions']][:len(names)]
        labels = [a.get('stat_id', '').removeprefix('stat:') for a in actions]
        if (labels not in (names, corrected) or
                any(a.get('type') != 'MODIFY_STAT' or a.get('operation') != 'ADD_PERCENT_POINTS'
                    or a.get('value') != float(number) for a in actions)):
            raise ValueError(f"Opening talent actions disagree with source: {lines[0]}")
        actions[names.index('hp')]['stat_id'] = 'stat:power'

    raw = talent.get('documented_mechanics_json')
    if not raw:
        return
    rows = json.loads(raw)
    if not isinstance(rows, list):
        return  # November's authored stat plans already use Power.
    for row in rows:
        if row.get('raw_English', '').strip() != lines[0]:
            continue
        # Some extracted groups alphabetize the concepts. The first modifier still
        # belongs to this exact source line; later HP modifiers retain their meaning.
        opening = next((modifier for mechanic in row.get('normalized_mechanics', [])
                        for modifier in mechanic.get('modifiers', [])), None)
        if opening and sorted(s.lower() for s in opening.get('concepts', [])) == sorted(names):
            opening['concepts'] = [s.title() for s in corrected]
        for term in list(row.get('recognized_terms', [])):
            if term.get('raw_term', '').lower() == 'hp' and term.get('canonical_concept') == 'HP':
                alias = dict(term, canonical_concept='Power', current_application_identity='stat:power',
                             classification='KNOWN_ALIAS', evidence='User-confirmed BASE talent opening attribute group')
                if re.search(r'\bhp\b', lines[0][match.end():], re.I):
                    if alias not in row['recognized_terms']:
                        row['recognized_terms'].append(alias)
                else:
                    term.update(alias)
    talent['documented_mechanics_json'] = json.dumps(rows, ensure_ascii=False)

CC_ALIASES = ('avoid control rate', 'avoid control', 'control resistance',
              'cc resistance', 'control immunity', 'immunity to cc', 'immune control rate')
IMMUNITY_ALIASES = {
    'weakness': 'weakened_state', 'weakened state': 'weakened_state',
    'weakened': 'weakened_state', 'imprisonment': 'imprison',
    'death seal': 'death_seal', 'death seed': 'death_seed', 'charm': 'charm',
    'chaos': 'chaos', 'fury reduction': 'fury_reduction', 's-super dodge': 's_super_dodge',
}
NATURES = {'fire': 'FIRE', 'water': 'WATER', 'earth': 'EARTH', 'eerth': 'EARTH',
           'wind': 'WIND', 'thunder': 'THUNDER', 'inactivated': 'NONE', 'unactivated': 'NONE'}
ROLES = {'support': 'SUPPORT', 'supporter': 'SUPPORT', 'assaulter': 'ASSAULTER', 'vanguard': 'VANGUARD'}
PERCENT = re.compile(r'(-?\d+(?:\.\d+)?)\s*%')
DYNAMIC = re.compile(r'\b(if|when|after|before|rounds?|turns?|chance|random|lowest|highest|every|per)\b', re.I)


def stat_labels(stats):
    labels = {}
    for stat in stats['stats']:
        for label in [stat['display_name'], *stat.get('aliases', [])]:
            # Sentence-shaped aliases are not labels inside a modifier expression.
            if not re.match(r'^(decrease|immune to)', label, re.I):
                labels[label.lower()] = [stat['id']]
    labels.update({label: ['stat:control_resistance'] for label in CC_ALIASES})
    labels.update({
        'defenses': ['stat:physical_defense', 'stat:strategy_defense'],
        'defense': ['stat:physical_defense', 'stat:strategy_defense'],
        'avoid injury': ['stat:avoid_injury'], 'avoid injury rate': ['stat:avoid_injury'],
        'health': ['stat:hp'], 's.attack': ['stat:s_attack'], 's. attack': ['stat:s_attack'], 'p.attack': ['stat:physical_attack'],
        'physical defense shield': ['stat:physical_defense_shield'],
        'p.def shield': ['stat:physical_defense_shield'],
        's.def shield': ['stat:strategy_defense_shield'],
        'strategy defense shield': ['stat:strategy_defense_shield'],
        'crit damage resistance': ['stat:crit_damage_resistance'],
        'resistance to ignore defense': ['stat:resistance_to_ignore_defense'],
        'heal rate': ['stat:healing_rate'], 'continuous recovery': ['stat:healing_rate'],
        'dot damage': ['stat:dot_damage'],
        'penetration damage': ['stat:penetration_damage'], 'pierce damage': ['stat:penetration_damage'],
        'resistance to penetration': ['stat:penetration_damage_resistance'],
        'resistance to penetration damage': ['stat:penetration_damage_resistance'],
        's.crit': ['stat:s_crit'], 's. crit': ['stat:s_crit'],
        's.block': ['stat:s_block'], 's. block': ['stat:s_block'],
        's.crit resistance': ['stat:s_crit_resistance'], 's. crit resistance': ['stat:s_crit_resistance'],
        's.block resistance': ['stat:s_block_resistance'], 's. block resistance': ['stat:s_block_resistance'],
        'total damage received': ['stat:final_damage_reduction'],
    })
    return labels


def chunks(text):
    """Split after a complete percentage modifier, preserving target/attribute lists.

    Commas before the coefficient belong to grouped labels/targets; parentheses
    contain coefficients, cap qualifiers or DoT types, not new recipients.
    """
    result, start, depth, saw_percent = [], 0, 0, False
    i = 0
    while i < len(text):
        char = text[i]
        if char == '(': depth += 1
        elif char == ')': depth = max(0, depth - 1)
        elif char == '%': saw_percent = True
        conjunction = re.match(r'\s+(?:and|but)\s+', text[i:], re.I) if depth == 0 else None
        if depth == 0 and saw_percent and (char in ',;' or conjunction) and (PERCENT.search(text[i+1:]) or re.search(r'\b(?:immune|immunity)\s+to\b', text[i+1:], re.I)):
            result.append(text[start:i].strip())
            i += len(conjunction.group()) if conjunction else 1
            start, saw_percent = i, False
            continue
        i += 1
    if text[start:].strip(): result.append(text[start:].strip())
    return result


def recipient(fragment, inherited=None, verb=None):
    """A new noun phrase replaces selector constraints, inheriting only its side.

    Everything after the recipient noun belongs to the modifier expression. In
    particular, 'chakra' inside that noun phrase is never offered to stat_labels.
    """
    f = re.sub(r'^(?:and|but)\s+', '', fragment.strip(), flags=re.I)
    f = re.sub(r'^(?:increases?|decreases?)\s+', '', f, flags=re.I)
    f = re.sub(r'^(?:their|his|her)\s+', '', f, flags=re.I)
    before_target = re.match(r'^(.*?)\s+for\s+(.+)$', f, re.I)
    if before_target:
        target, body = recipient(before_target[2], inherited, verb)
        return target, before_target[1]+' '+body
    named = ninja_selectors.named_target(f)
    if named: return named, ''
    # Explicit named recipients use editorial aliases only during import. Runtime
    # sees group IDs and structured membership, never a name comparison.
    for group in ninja_selectors.load()['groups']:
        for label in group['source_labels']:
            if ',' in label: continue
            match = re.match(r"^(?:(ally|enemy)\s+)?(?:\((assaulter|vanguard|support)\)\s+)?"
                             +re.escape(label)+r"(?:\s+(allies|enemies))?(?:['’]s?|s['’])?\s+", f, re.I)
            if match:
                side = 'ENEMY' if (match[1] or '').lower() == 'enemy' or (match[3] or '').lower() == 'enemies' else 'ALLY'
                target = {'side': side, 'selection': 'ALL', 'include_self': side == 'ALLY',
                          'character_group_ids': [group['id']]}
                if match[2]: target['roles'] = [ROLES[match[2].lower()]]
                return target, f[match.end():]
    if re.match(r'^self\b', f, re.I):
        return {'side': 'SELF', 'selection': 'ALL'}, re.sub(r'^self\s*', '', f, flags=re.I)
    main = re.match(r"^main character(?:['’]s)?\s*", f, re.I)
    if main:
        return {'side': 'ALLY', 'selection': 'ALL', 'include_self': True, 'is_main_character': True}, f[main.end():]
    noun = re.search(r"\b(allies|ally|enemies|enemy|supporters?|assaulters?|vanguards?)\b(?:['’]s?|s['’])?", f, re.I)
    if not noun:
        return inherited, f
    # Recipient nouns must precede stat expressions. 'Enemy attack reduction' is
    # handled separately in an own-immunity clause, never as an enemy recipient.
    prefix = f[:noun.end()]
    gender_tail = re.match(r"^\s+(male|female)\s+ninjas?(?:['’]s?|s['’])?", f[len(prefix):], re.I)
    if gender_tail: prefix += gender_tail.group()
    while True:
        next_noun = re.match(r"^[\s,/'’]*(?:and\s+)?(?:supporters?|assaulters?|vanguards?)\b(?:['’]s?|s['’])?", f[len(prefix):], re.I)
        if not next_noun: break
        prefix += next_noun.group()
    # 'enemy vanguard' and 'ally water chakra allies' can have two recipient nouns.
    tail_noun = re.match(r"^[\s,]*(?:(?:all|fire|water|earth|eerth|wind|thunder|chakra|nature|inactivated|unactivated|and)\b[\s,]+)*(?:allies|enemies|supporters?|assaulters?|vanguards?)\b(?:['’]s?|s['’])?", f[len(prefix):], re.I)
    if tail_noun:
        prefix += tail_noun.group()
        while True:
            next_noun = re.match(r"^[\s,/'’]*(?:and\s+)?(?:supporters?|assaulters?|vanguards?)\b(?:['’]s?|s['’])?", f[len(prefix):], re.I)
            if not next_noun: break
            prefix += next_noun.group()
    side = 'ENEMY' if re.search(r'\benem(?:y|ies)\b', prefix, re.I) else 'ALLY' if re.search(r'\ball(?:y|ies)\b', prefix, re.I) else inherited['side'] if inherited else 'ENEMY' if verb == 'decrease' else 'ALLY'
    target = {'side': side, 'selection': 'ALL'}
    if side == 'ALLY': target['include_self'] = True
    nature = [value for label, value in NATURES.items() if re.search(r'\b'+label+r'\b', prefix, re.I)]
    roles = [value for label, value in ROLES.items() if re.search(r'\b'+label+r's?\b', prefix, re.I)]
    if nature: target['natures'] = list(dict.fromkeys(nature))
    if roles: target['roles'] = list(dict.fromkeys(roles))
    gender = re.search(r'\b(male|female)\b', prefix, re.I)
    if gender: target['genders'] = [gender[1].upper()]
    remainder = f[len(prefix):]
    if re.match(r'^\s*\(?\s*(?:except|excluding)\s+self\)?', remainder, re.I):
        target['include_self'] = False
        remainder = re.sub(r'^\s*\(?\s*(?:except|excluding)\s+self\)?', '', remainder, flags=re.I)
    if re.search(r'\b(naruto|kushina|jinchuriki|uchiha|family|konoha)\b', prefix, re.I):
        return None, remainder
    if roles and nature and re.search(r'\bor\b', prefix, re.I): return None, remainder
    return target, remainder


def modify(stat, value, body):
    action = {'type': 'MODIFY_STAT', 'stat_id': stat, 'operation': 'ADD_PERCENT_POINTS',
              'value': value, 'stacking_rule': 'ADDITIVE'}
    if re.search(r'(?:can )?exceed cap', body, re.I): action['cap_policy'] = 'CAN_EXCEED_CAP'
    if stat == 'stat:dot_damage':
        types = re.search(r'\(([^()]*)\)', body)
        if types:
            names = [re.sub(r'\s+each\b.*', '', name, flags=re.I).strip()
                     for name in re.split(r',|/|\bor\b|\band\b', types[1])]
            action['dot_types'] = ['status:'+re.sub(r'[^a-z0-9]+', '_', name.lower()).strip('_')
                                   for name in names if name and not re.search(r'\d|etc', name, re.I)]
    return action


def immunity(text, stats):
    """Own immunity sentence: percentage resistances and categorical properties."""
    body = re.sub(r'^immune\s+(?:to\s+)?', '', text, flags=re.I).rstrip('.')
    aliases = dict(IMMUNITY_ALIASES)
    for status in stats.get('statuses', []):
        # Adding a CC help alias must not rewrite previously recorded immunity IDs.
        # Their normalization/coverage is separate from the CC application import.
        if status.get('control_function'): continue
        for name in [status['display_name'], *status.get('aliases', [])]:
            aliases.setdefault(name.lower(), status['id'].split(':')[1])
    actions, pending, shared_cc_percentage = [], [], None
    # Percent-before-label and label-before-percent are both scoped to this own clause.
    for part in re.split(r',|\band\b', body, flags=re.I):
        part = part.strip()
        if not part: continue
        percent = PERCENT.search(part)
        if percent:
            sid = ('stat:penetration_damage_resistance' if re.search(r'penetration|pierce', part, re.I)
                   else 'stat:attack_reduction_resistance' if re.search(r'attack reduction', part, re.I)
                   else 'stat:weaken_enemy_attack' if re.search(r'enem(?:y|ies)[\s\u2019\']+attack', part, re.I)
                   else 'stat:s_block_resistance' if re.search(r's\.\s*block|special block', part, re.I)
                   else 'stat:s_crit_resistance' if re.search(r's\.\s*crit|special crit', part, re.I)
                   else 'stat:control_resistance' if re.search(r'control rate|'+'|'.join(re.escape(a) for a in CC_ALIASES), part, re.I)
                   else 'stat:reflect_resistance' if re.search(r'reflect rate|reflect damage|damage reflection', part, re.I)
                   else 'stat:attack_reduction_resistance' if re.search(r'attack reduction', part, re.I)
                   else 'stat:resistance_to_ignore_defense' if re.search(r'ignore defense', part, re.I) else None)
            if sid: actions.append(modify(sid, float(percent[1]), part))
            else: pending.append(part)
            shared_cc_percentage = float(percent[1]) if sid == 'stat:control_resistance' else None
            continue
        name = part.lower().strip(" .'")
        if name in ('defense', 'defenses') and shared_cc_percentage is not None:
            actions.append(modify('stat:ignore_defense', shared_cc_percentage, part))
            shared_cc_percentage = None
            continue
        shared_cc_percentage = None
        if name in stat_labels(stats):
            pending.append(part)
            continue
        ident = aliases.get(name, re.sub(r'[^a-z0-9]+', '_', name).strip('_'))
        # Literal categorical identity is safe even when its combat implementation is
        # unknown. An enumeration without a coefficient is never 'CC +100'.
        if ident: actions.append({'type': 'ADD_IMMUNITY', 'mechanic_id': 'mechanic:'+ident})
    return actions, pending


def attacked_event(text):
    """Only the confirmed cleanse-event grammar; trailing immunity stays permanent."""
    match = re.fullmatch(r"After being attacked, has (?:a )?(\d+(?:\.\d+)?)% chance to dispel "
                         r"(self|(?:(\d+) random allies')) debuffs, (immune to .+)", text, re.I)
    if not match: return None
    target = {'side': 'SELF', 'selection': 'ALL'} if match[2].lower() == 'self' else {
        'side': 'ALLY', 'selection': 'RANDOM', 'include_self': True, 'quantity': int(match[3])}
    return {'trigger': 'ON_BEING_ATTACKED', 'chance': float(match[1]),
            'lifetime': {'type': 'INSTANT'}, 'target': target,
            'actions': [{'type': 'CLEANSE_DEBUFFS'}], 'permanent': match[4]}


def penetration_actions(text, trigger='ON_SKILL'):
    """Explicit immediate penetration components; no normal damage inference.

    The ability's ordinary attack scope is only inherited for an unqualified
    component when that ordinary attack explicitly names all enemies.
    """
    groups = []
    default = None
    for line in text.splitlines():
        if re.match(r'^Attacks (?:all )?enemies\b', line, re.I):
            default = {'side':'ENEMY','selection':'ALL'}
        death = bool(re.match(r'^Upon death,', line, re.I))
        for fragment in re.split(r',\s*(?:and\s+)?(?=(?:deals?|makes?)\b)', line, flags=re.I):
            chance = re.match(r'^(\d+(?:\.\d+)?)%\s+chance to\s+', fragment, re.I)
            body = fragment[chance.end():] if chance else re.sub(r'^Upon death,\s*', '', fragment, flags=re.I)
            hit = re.search(r'\bdeals?\s+(\d+(?:\.\d+)?)%\s+(?:rate\s+)?(?:(physical|strategy)(?:\s+attack)?\s+)?(?:penetration|pierce) damage\b([^,.]*)', body, re.I)
            before = None
            if not hit:
                hit = re.search(r'\bare dealt\s+(\d+(?:\.\d+)?)%\s+(?:rate\s+)?(?:(physical|strategy)(?:\s+attack)?\s+)?(?:penetration|pierce) damage\b([^,.]*)', body, re.I)
                if hit: before=body[:hit.start()]
            if not hit:
                reverse = re.search(r'\bdeals?\s+(?:penetration|pierce) damage\s+to\s+(.+?)\s+with\s+(\d+(?:\.\d+)?)%\s+rate', body, re.I)
                if not reverse: continue
                coefficient, basis, tail = float(reverse[2]), 'PRIMARY_ATTACK', reverse[1]
            else:
                coefficient = float(hit[1]); basis = {'physical':'PHYSICAL_ATTACK','strategy':'STRATEGY_ATTACK'}.get((hit[2] or '').lower(),'PRIMARY_ATTACK')
                tail = before if before is not None else re.sub(r'^\s+to\s+', '', hit[3], flags=re.I).strip()
            target = None
            if tail:
                ranked = re.fullmatch(r'(?:the )?(highest|lowest) hp enemy',tail,re.I)
                random = re.fullmatch(r'(\d+) random enem(?:y|ies)',tail,re.I)
                if ranked: target={'side':'ENEMY','selection':ranked[1].upper(),'quantity':1,'ranking_key':'CURRENT_HP'}
                elif random: target={'side':'ENEMY','selection':'RANDOM','quantity':int(random[1])}
                else:
                    target,remainder=recipient(tail,None,'decrease')
                    if remainder.strip(" .,'’"): target=None
            else: target=default
            if not target: continue
            event={'target':target,'actions':[{'type':'DEAL_DAMAGE','basis':basis,'coefficient':coefficient,'damage_type':'PIERCE'}],
                   'trigger':'ON_DEATH' if death else trigger,'lifetime':{'type':'INSTANT'},'source_text':line}
            if chance:event['chance']=float(chance[1])
            groups.append(event)
    return groups


def reactive_modifiers(text, stats):
    """Confirmed numerical Counter/Aid/gender clauses triggered by being hit.

    Preserve unspecified duration instead of adding the modifier to permanent
    totals. Other reactive grammars retain their existing coverage.
    """
    prefix = re.match(r'^(?:When attacked|After being attacked),\s*', text, re.I)
    if not prefix: return []
    events = skill_modifiers(text[prefix.end():], stats)
    for event in events:
        event.update(trigger='ON_BEING_ATTACKED', source_text=text,
                     resolution_timing='AFTER_DAMAGE')
    return events


def skill_modifiers(text, stats):
    """Confirmed Counter/Aid and gender-scoped numerical clauses in skills.

    An absent duration is explicit in the model. Chance/status application and
    other skill grammars retain their existing documented coverage.
    """
    groups=[]
    for line in text.splitlines():
        if not re.match(r'^(?:increases?|decreases?)\b',line,re.I): continue
        if not re.search(r'\b(?:counter rate|aid rate|male|female)\b',line,re.I): continue
        duration=re.search(r'\s+for (\d+) rounds?\b',line,re.I)
        converted=re.sub(r'\s+for \d+ rounds?\b','',line,flags=re.I)
        for target,actions in parse(converted,stats)[0]:
            groups.append({'target':target,'actions':actions,'source_text':line,'trigger':'ON_SKILL',
                           'lifetime':{'type':'TIMED','duration_rounds':int(duration[1])} if duration else {'type':'UNSPECIFIED'}})
    return groups


def parse(text, stats):
    """Return (target/actions groups, unresolved permanent fragments)."""
    text = re.sub(r'^[^%.\n]+:\s+(?=(?:immune|gains?|increases?|decreases?)\b)', '', text, flags=re.I)
    sentences = re.split(r'(?<!\b[A-Za-z]\.)(?<=[.!?])\s+(?=[A-Z0-9])', text)
    if len(sentences) > 1:
        groups, pending = [], []
        for sentence in sentences:
            converted, unknown = parse(sentence, stats)
            groups.extend(converted)
            pending.extend(unknown)
        return groups, pending
    own_resistance = re.fullmatch(r'(\d+(?:\.\d+)?)%\s+self[- ]resistance to ignore defense\.?', text, re.I)
    if own_resistance:
        return [({'side':'SELF','selection':'ALL'}, [modify('stat:resistance_to_ignore_defense',float(own_resistance[1]),text)])], []
    event = attacked_event(text)
    if event: return parse(event['permanent'], stats)
    # 'Born with' states the bearer's own permanent values: SELF modifiers. An item may
    # only carry an explicit cap permission; any other parenthetical (a PvE exclusion)
    # is a condition and stays with its own grammar.
    born = re.fullmatch(r'Born with (.+?)\.?', text, re.I)
    if born:
        items = [re.fullmatch(r'(\d+(?:\.\d+)?)%\s+([^()]+?)(\s*\(can exceed cap\))?', item.strip(), re.I)
                 for item in re.split(r',\s*(?:and\s+)?|\s+and\s+(?=\d)', born[1])]
        if all(items):
            return parse(' '.join(f'Increases self {m[2]} by {m[1]}%{m[3] or ""}.' for m in items), stats)
    # 'When (this ninja is) in battle' restates the while-source-active lifetime of a
    # talent aura; it is neither an event nor a scenario condition.
    in_battle = re.match(r'When (?:this ninja is )?in battle,\s*', text, re.I)
    if in_battle: return parse(text[in_battle.end():], stats)
    ignore = re.fullmatch(r'All allies ignore (\d+(?:\.\d+)?)% enemy defenses\.?', text, re.I)
    if ignore: return parse(f"Increases all allies' ignore defense by {ignore[1]}%.", stats)
    own_stat = re.fullmatch(r'Self (.+?) by (\d+(?:\.\d+)?)%\.?', text, re.I)
    if own_stat and own_stat[1].lower() in stat_labels(stats):
        return parse(f'Increases self {own_stat[1]} by {own_stat[2]}%.', stats)
    # One ally chosen by an HP ranking: a single-target, never a team aura.
    ranked = re.fullmatch(r'Increases the (.+?) of the (lowest|highest) hp ally by (\d+(?:\.\d+)?)%\.?', text, re.I)
    ranked_ids = stat_labels(stats).get(ranked[1].lower()) if ranked else None
    if ranked_ids:
        target = {'side': 'ALLY', 'selection': ranked[2].upper(), 'include_self': True,
                  'quantity': 1, 'ranking_key': 'CURRENT_HP'}
        return [(target, [modify(sid, float(ranked[3]), text) for sid in ranked_ids])], []
    if DYNAMIC.search(text):
        return [], [text] if re.search(r'\b(?:immune\s+to|gains?\s+immunity\s+to)\b',text,re.I) else []
    if re.match(r'^immune\s+(?:to\b|control\b)', text, re.I):
        actions, pending = immunity(text, stats)
        return ([({'side': 'SELF', 'selection': 'ALL'}, actions)] if actions else []), pending
    if re.match(r'^gains?\s+immunity\s+to\b', text, re.I):
        actions, pending = immunity(re.sub(r'^gains?\s+immunity', 'Immune', text, flags=re.I), stats)
        return ([({'side': 'SELF', 'selection': 'ALL'}, actions)] if actions else []), pending
    if re.match(r'^gains?\s+\d', text, re.I):
        text = re.sub(r'^gains?\s+', 'Increases self ', text, flags=re.I)
    verb_match = re.match(r'^(increases?|decreases?)\b', text, re.I)
    if not verb_match: return [], []
    labels = stat_labels(stats)
    expression = re.compile(r'(?<![a-z])('+'|'.join(re.escape(s) for s in sorted(labels, key=len, reverse=True))+r')(?![a-z])', re.I)
    target, last_stats, groups, pending = None, [], [], []
    verb = 'decrease' if verb_match[1].lower().startswith('decrease') else 'increase'
    if re.match(r'^increases?\s+block rate\s+by\b', text, re.I):
        target = {'side': 'SELF', 'selection': 'ALL'}
    # A trailing recipient governs the entire coordinated modifier construction.
    # Parse it before commas in the recipient list, not after a percentage split.
    trailing = re.match(r'^(increases?|decreases?)\s+(.+?)\s+for\s+([^%]+)$', text, re.I)
    if trailing:
        target, remainder = recipient(trailing[3], None, verb)
        if not target or remainder.strip(" .,'’"):
            return [], [text]
        text = trailing[1]+' '+trailing[2]
    for fragment in chunks(text):
        gained_immunity = re.match(r'^(?:and\s+)?(?:gains?\s+)?immunity\s+to\b', fragment, re.I)
        if gained_immunity and (re.match(r'^(?:and\s+)?gains?\b', fragment, re.I) or (not PERCENT.search(fragment) and target and target['side']=='SELF')):
            acts, unknown = immunity('Immune to '+fragment[gained_immunity.end():], stats)
            if acts: groups.append(({'side':'SELF','selection':'ALL'}, acts))
            pending.extend(unknown)
            continue
        own_immune = re.search(r'\bimmune\s+to\b', fragment, re.I)
        if own_immune:
            # A separately introduced own immunity never inherits an allied scope.
            if own_immune.start() == 0:
                acts, unknown = immunity(fragment, stats)
                numeric = [a for a in acts if a['type'] != 'ADD_IMMUNITY']
                categorical = [a for a in acts if a['type'] == 'ADD_IMMUNITY']
                if numeric: groups.append((target or {'side': 'SELF', 'selection': 'ALL'}, numeric))
                if categorical: groups.append(({'side': 'SELF', 'selection': 'ALL'}, categorical))
                pending.extend(unknown)
            else: pending.append(fragment)
            continue
        changed_verb = re.match(r'^(?:(?:and|but)\s+)?(increases?|decreases?)\b', fragment, re.I)
        if changed_verb: verb = 'decrease' if changed_verb[1].lower().startswith('decrease') else 'increase'
        role_list = re.search(r"\b(vanguards?|assaulters?|supporters?|supports?)\s*/\s*(vanguards?|assaulters?|supporters?|supports?)(?:\s*/\s*(vanguards?|assaulters?|supporters?|supports?))*", fragment, re.I)
        value_list = re.search(r'\bby\s+((?:\d+(?:\.\d+)?%?\s*/\s*)+\d+(?:\.\d+)?%)', fragment, re.I)
        if role_list and value_list:
            values = [float(v.strip().rstrip('%')) for v in value_list[1].split('/')]
            role_names = re.findall(r'vanguard|assaulter|support', role_list[0], re.I)
            if len(role_names) == len(values):
                next_target, _ = recipient(fragment, target, verb)
                # The stat can precede a parenthesized role list ("HP (V/A/S)").
                stat_body = fragment[:role_list.start()] + fragment[role_list.end():]
                stat_body = re.sub(r'\b(?:increases?|decreases?|allies|ally|enemies|enemy)\b', '', stat_body, flags=re.I)
                ids = list(dict.fromkeys(sid for m in expression.finditer(stat_body) for sid in labels[m[1].lower()]))
                if next_target and ids:
                    for role, percentage in zip(role_names, values):
                        scoped = {**next_target, 'roles': [ROLES[role.lower()]]}
                        value = percentage * (-1 if verb == 'decrease' else 1)
                        groups.append((scoped, [modify(sid, value, fragment) for sid in ids]))
                    target, last_stats = next_target, ids
                    continue
        next_target, body = recipient(fragment, target, verb)
        coefficient_body = re.sub(r'\([^)]*\)', '', body) if re.search(r'\bdot damage\b', body, re.I) else body
        percentages = list(PERCENT.finditer(coefficient_body))
        if len(percentages) != 1:
            pending.append(fragment)
            if next_target: target = next_target
            continue
        percentage = percentages[0]
        # '93% speed' has its label after the coefficient. Unvalued attributes
        # preceding it are not assigned the speed's number.
        suffix = body[percentage.end():]
        label_body = suffix if expression.search(suffix) and not expression.search(body[:percentage.start()].split(',')[-1]) else body
        if re.search(r'\bdot damage\b', body, re.I): label_body = coefficient_body
        matches = list(expression.finditer(label_body))
        if matches:
            # Words before the first stat that were not consumed by the recipient
            # grammar must not be discarded (for example a named Ninja after a role).
            head = label_body[:matches[0].start()]
            head = re.sub(r'\b(?:and|by|with|of|the)\b', '', head, flags=re.I)
            if re.search(r'[a-z]', head, re.I):
                pending.append(fragment)
                target = None
                continue
        ids = [sid for match in matches for sid in labels[match[1].lower()]]
        if not ids and next_target and next_target != target: ids = last_stats
        if not next_target or not ids:
            pending.append(fragment)
            target = next_target
            continue
        target, last_stats = next_target, list(dict.fromkeys(ids))
        value = float(percentage[1]) * (-1 if verb == 'decrease' else 1)
        if re.search(r'\btotal damage received\b', body, re.I): value = -value
        groups.append((target, [modify(sid, value, body) for sid in last_stats]))
    return groups, pending
