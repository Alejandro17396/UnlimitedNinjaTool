"""Seed known CC identities from existing help; project the mechanical authority to help.

Run once with --seed to incorporate documented identities into the authored reference.
Ordinary --check validates both catalogues and the generated canonical-ID projection.
No combat behavior is implemented here.
"""
import argparse
import json
import hashlib
from pathlib import Path

REPO = Path(__file__).resolve().parents[1]


def read(path):
    return json.loads(path.read_text(encoding='utf8'))


def authored_seed_files():
    """Keep runtime generated references separate from immutable authored inputs."""
    files = read(REPO/'data/catalogue.json')['content_files']
    sources = read(REPO/'data/intake/cc-curated-seed-sources.json')
    if not set(sources).issubset(files):
        raise ValueError('Curated CC seed binding has no runtime reference')
    return [sources.get(path, path) for path in files]


def write(path, data):
    text = json.dumps(data, ensure_ascii=False, indent=2)+'\n'
    if not path.exists() or path.read_text(encoding='utf8') != text:
        path.write_text(text, encoding='utf8')


def documented_function(help_definition):
    description = help_definition['description']
    if 'attack itself' in description:
        return 'SELF_ATTACK'
    if 'forces normal attack' in description:
        return 'FORCE_NORMAL'
    if 'loses its turn' in description or 'acting or moving' in description:
        return 'TURN_LOSS'
    raise ValueError('Undocumented CC function '+help_definition['id'])


def project(stats, help_catalogue, bindings):
    statuses = {s['id']: s for s in stats['statuses']}
    help_by_id = {h['id']: h for h in help_catalogue['definitions']}
    result = {}
    for identity, help_id in bindings.items():
        status, definition = statuses[identity], help_by_id[help_id]
        expected_removal = {'Can be cleansed.': 'CLEANSABLE',
                            'Cannot be cleansed.': 'UNCLEANSABLE'}[definition['removal']]
        if (status['control_function'] != documented_function(definition)
                or status['removal_policy'] != expected_removal
                or not any(m.get('category') == 'CC' for m in status['mechanics'])):
            raise ValueError('Help/mechanical CC disagreement: '+identity)
        result[identity] = {'help_id': help_id, 'removal_policy': status['removal_policy'],
                            'control_function': status['control_function']}
    return result


def refresh_help_inventory(package):
    """Refresh source hashes after a mechanical regeneration, preserving prose evidence.

    The help occurrence inventory audits original/display prose, not skill actions.
    Mechanical changes do not require transcribing its already accepted 813 mentions.
    """
    path = REPO/'data/status-help/inventory.json'
    inventory = read(path)
    for source in inventory['sources']:
        content = package/source['file']
        document = read(content)
        for occurrence in source['occurrences']:
            block = document
            for key in occurrence['path'].split('/'):
                block = block[int(key)] if isinstance(block, list) else block[key]
            if not any(k in block for k in ('original_text','display_text','source_text')):
                raise ValueError('Help occurrence location no longer resolves: '+occurrence['path'])
        source['sha256'] = hashlib.sha256(content.read_bytes()).hexdigest()
    write(path, inventory)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--seed', action='store_true')
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    path = REPO/'data/reference/stats.json'
    stats = read(path)
    help_catalogue = read(REPO/'frontend/src/status-help/catalogue.json')
    bindings = read(REPO/'data/reference/cc-help-bindings.json')
    if args.seed:
        by_id = {s['id']: s for s in stats['statuses']}
        help_by_id = {h['id']: h for h in help_catalogue['definitions']}
        for identity, help_id in bindings.items():
            definition = help_by_id[help_id]
            if identity not in by_id:
                aliases = list(dict.fromkeys(a for a in definition['aliases']
                                            if a.lower() != identity.split(':')[1].replace('_', ' ')))
                status = {'id': identity, 'display_name': identity.split(':')[1].replace('_', ' ').title(),
                          'aliases': aliases, 'removal_policy': 'CLEANSABLE',
                          'default_magnitude': None,
                          'mechanics': [{'type': 'CLASSIFICATION', 'category': 'CC'}]}
                stats['statuses'].append(status)
                by_id[identity] = status
            by_id[identity]['control_function'] = documented_function(definition)
            seen = set()
            aliases = []
            for alias in by_id[identity]['aliases']:
                if alias.lower() not in seen:
                    aliases.append(alias)
                    seen.add(alias.lower())
            by_id[identity]['aliases'] = aliases
        write(path, stats)
    projection = project(stats, help_catalogue, bindings)
    output = REPO/'frontend/src/status-help/cc-mechanics.json'
    if args.check:
        if read(output) != projection:
            raise ValueError('Stale CC help projection; regenerate with tools/cc_catalogue.py')
    else:
        write(output, projection)
    print('CC identities/help coherent: '+str(len(projection)))


if __name__ == '__main__':
    main()
