"""Prove that a regenerated Intake package differs from the previous one only where it is meant to.

Usage: python tools/verify_package_diff.py OLD_PACKAGE NEW_PACKAGE

Checks, and fails (exit 1) on any violation:
  * the same content files, evidence files and derived manifests exist, plus only the audit report;
  * every definition is identical once `display_text` is removed, so `source_text`, effect ids, stats,
    statuses, pieces, assets and links are byte-equivalent, EXCEPT the structured additions listed in
    `data/intake/stat-resolution-decisions.json`: those bonuses may differ in `effects` (and the
    editorial note about the unresolved mapping) only by exactly the decided `MODIFY_STAT`
    contribution being added, and nowhere else;
  * `stats.json` differs only by the added `display_groups`;
  * `assets.json`, every `batch-*-assets.json` and `report.json` are identical; every evidence file is
    identical except for the machine-specific prefix of provenance paths (`redact_local_paths`); and
    the media listed by `integrity.json` have identical hashes;
  * `catalogue.json` and the batch manifests differ only in `pack_version`.
Prints the display changes and the exact mechanical changes found.
"""
import copy
import json
import sys
from pathlib import Path

from intake_pipeline import redact_local_paths

REPO = Path(__file__).resolve().parents[1]


def read(path):
    return json.loads(Path(path).read_text(encoding='utf-8-sig'))


def strip_display(value):
    if isinstance(value, dict):
        return {k: strip_display(v) for k, v in value.items() if k != 'display_text'}
    if isinstance(value, list):
        return [strip_display(v) for v in value]
    return value


def bonuses(definition):
    """Yield (path, bonus) for every set, pair and full-set bonus, in both stages and variants."""
    def of(node, prefix):
        for i, b in enumerate(node.get('set_bonuses') or []):
            yield f'{prefix}set_bonuses[{i}]', b
        for i, b in enumerate(node.get('pair_bonuses') or []):
            yield f'{prefix}pair_bonuses[{i}]', b
        if node.get('full_set_bonus'):
            yield f'{prefix}full_set_bonus', node['full_set_bonus']
    yield from of(definition, '')
    for v in definition.get('variants') or []:
        yield from of(v, f"variants[{v.get('stage')}].")


def action_key(action):
    return json.dumps(action, sort_keys=True)


def decided_additions(decisions, definition, source_text):
    """The contributions the decisions add to a bonus with this source text."""
    return [(d['stat_id'], d['value']) for d in decisions
            if d['definition'] == definition and d['clause'] in source_text]


def check_decided_bonus(name, path, old, new, additions, fail, found):
    """Old and new bonus may differ in effects/editorial_notes only by the decided additions."""
    old_effects = [{k: v for k, v in e.items() if k != 'id'} for e in old['effects']]
    new_effects = [{k: v for k, v in e.items() if k != 'id'} for e in new['effects']]
    expected = copy.deepcopy(old_effects)
    target = next((e for e in expected if e['trigger'] == 'ALWAYS' and e['calculation_support'] == 'FULL'), None)
    if target is None:
        # The bonus had no static effect (only a dynamic clause): the decision creates the first one.
        target = {'trigger': 'ALWAYS', 'resolution_timing': 'IMMEDIATE', 'lifetime': {'type': 'WHILE_SOURCE_ACTIVE'},
                  'target': {'side': 'SELF', 'selection': 'ALL'}, 'conditions': [], 'actions': [],
                  'calculation_support': 'FULL', 'source_text': old['source_text']}
        expected.append(target)
    for stat_id, value in additions:
        target['actions'].append({'type': 'MODIFY_STAT', 'stat_id': stat_id, 'operation': 'ADD_PERCENT_POINTS',
                                  'value': value, 'stacking_rule': 'ADDITIVE'})
    key = lambda e: json.dumps({**e, 'actions': sorted(action_key(a) for a in e['actions'])}, sort_keys=True)
    if sorted(map(key, expected)) != sorted(map(key, new_effects)):
        fail(f'{name} {path}: effects differ beyond the decided additions')
        return
    for stat_id, value in additions:
        found.append((name, path, old['stage'], stat_id, value))


def main(old, new):
    old, new = Path(old), Path(new)
    failures = []

    def fail(message):
        failures.append(message)

    decisions_file = REPO / 'data/intake/stat-resolution-decisions.json'
    decisions = read(decisions_file)['decisions'] if decisions_file.exists() else []
    decided_definitions = {d['definition'] for d in decisions}

    def files(root):
        return {p.relative_to(root).as_posix() for p in root.rglob('*') if p.is_file() and 'assets/' not in p.relative_to(root).as_posix()}
    old_files, new_files = files(old), files(new)
    if old_files - new_files:
        fail(f'files missing from the new package: {sorted(old_files - new_files)[:5]}')
    extra = new_files - old_files
    if extra != {'display-normalization.json'}:
        fail(f'unexpected new files: {sorted(extra)}')
    changed_defs, changed_bonuses, total_bonuses = 0, 0, 0
    mechanical = []
    for name in sorted(old_files & new_files):
        a, b = read(old / name), read(new / name)
        if name.startswith('content/'):
            ident = a.get('id')
            a_cmp, b_cmp = copy.deepcopy(a), copy.deepcopy(b)
            if ident in decided_definitions:
                for (pa, ba), (pb, bb) in zip(bonuses(a_cmp), bonuses(b_cmp)):
                    additions = decided_additions(decisions, ident, ba.get('source_text') or '')
                    if ba['effects'] != bb['effects'] or ba.get('editorial_notes') != bb.get('editorial_notes'):
                        if not additions:
                            fail(f'{name} {pa}: effects changed without a decision')
                            continue
                        check_decided_bonus(ident, pa, ba, bb, additions, fail, mechanical)
                        for holder in (ba, bb):  # accepted; compare the rest of the document strictly
                            holder['effects'], holder['editorial_notes'] = [], []
            if strip_display(a_cmp) != strip_display(b_cmp):
                fail(f'{name}: content differs beyond display_text')
                continue
            definition_changed = False
            for (pa, ba), (pb, bb) in zip(bonuses(a), bonuses(b)):
                total_bonuses += 1
                if ba.get('source_text') != bb.get('source_text'):
                    fail(f'{name} {pa}: source_text changed')
                if ba.get('display_text') != bb.get('display_text'):
                    changed_bonuses += 1
                    definition_changed = True
            changed_defs += definition_changed
        elif name == 'stats.json':
            stripped = {k: v for k, v in b.items() if k != 'display_groups'}
            if stripped != a:
                fail('stats.json: differs beyond the added display_groups')
        elif name == 'catalogue.json' or (name.startswith('batch-') and not name.endswith('-assets.json')):
            drop = lambda d: {k: v for k, v in d.items() if k != 'pack_version'}
            if drop(a) != drop(b):
                fail(f'{name}: differs beyond pack_version')
        elif name.startswith('evidence/'):
            if redact_local_paths(a) != b:
                fail(f'{name}: evidence changed beyond the redacted local path prefixes')
        elif name == 'integrity.json':
            old_media = {k: v for k, v in a['files'].items() if k.startswith('assets/')}
            new_media = {k: v for k, v in b['files'].items() if k.startswith('assets/')}
            if old_media != new_media:
                fail('integrity.json: media hashes differ')
            for k in set(a['files']) - set(b['files']):
                fail(f'integrity.json: {k} disappeared')
        elif a != b:
            fail(f'{name}: changed')
    expected_total = sum(d['rows'] for d in decisions)
    if len(mechanical) != expected_total:
        fail(f'expected {expected_total} decided contributions, found {len(mechanical)}')
    print(f'definitions with a changed display_text: {changed_defs}; bonuses changed: {changed_bonuses} of {total_bonuses}')
    print(f'mechanical changes (decided structured additions): {len(mechanical)}')
    for entry in mechanical:
        print('   +', entry)
    if failures:
        print('FAILED')
        for message in failures[:30]:
            print(' -', message)
        return 1
    print('OK: only display_text, the decided structured additions, the display group and the derived '
          'manifests, integrity and audit report changed')
    return 0


if __name__ == '__main__':
    sys.exit(main(*sys.argv[1:3]))
