"""Editorial recipient data. Membership is resolved at import, never by runtime names."""
import json
import re
import unicodedata
from pathlib import Path

DATA = Path(__file__).resolve().parents[1] / 'data/reference/ninja-selectors.json'


def load():
    return json.loads(DATA.read_text(encoding='utf-8'))


def key(value):
    value = ''.join(c for c in unicodedata.normalize('NFKD', value) if not unicodedata.combining(c))
    return re.sub(r'[^a-z0-9]+', ' ', value.lower()).strip()


def named_target(value, side='ALLY'):
    value = re.sub(r"(?:['’]s)?\s*$", '', value.strip().rstrip('.'))
    for group in load()['groups']:
        if key(value) in [key(label) for label in group['source_labels']]:
            return {'side': side, 'selection': 'ALL', 'include_self': side == 'ALLY',
                    'character_group_ids': [group['id']]}
    names = [name.strip() for name in re.split(r',|\band\b', value) if name.strip()]
    if len(names) > 1:
        targets = [named_target(name, side) for name in names]
        if all(targets):
            return {'side': side, 'selection': 'ALL', 'include_self': side == 'ALLY',
                    'character_group_ids': list(dict.fromkeys(g for t in targets for g in t['character_group_ids']))}
    return None


def classification(ident):
    data = load()
    members = [g['id'] for g in data['groups'] if ident in g['members']]
    result = {'character_group_ids': members} if members else {}
    if data['genders'].get(ident): result['gender'] = data['genders'][ident]
    return result


def sync_seed_metadata():
    """Regenerate owned seed metadata from the same editorial source as Intake.

    The portable disk manifest and embedded seed must be identical. No ability,
    original_text/source_text or Intake evidence is changed by this operation.
    """
    root=Path(__file__).resolve().parents[1]
    manifest=json.loads((root/'data/catalogue.json').read_text(encoding='utf-8'))
    for filename in manifest['content_files']:
        path=root/filename
        original=path.read_text(encoding='utf-8')
        doc=json.loads(original)
        if doc['kind']!='ninja_definition':continue
        doc.pop('character_group_ids',None)
        doc.pop('gender',None)
        doc.update(classification(doc['id']))
        generated=json.dumps(doc,ensure_ascii=False,indent=2)+'\n'
        if generated!=original:path.write_text(generated,encoding='utf-8')
