#!/usr/bin/env python3
from __future__ import annotations

import json
import sys
from collections import defaultdict
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[1]


def load_json(rel: str | Path) -> dict[str, Any]:
    p = Path(rel)
    if not p.is_absolute():
        p = ROOT / p
    return json.loads(p.read_text(encoding='utf-8'))


def stage_num(stage: str | None) -> int:
    if not stage or stage == 'BASE':
        return 0
    if stage.startswith('AW') and stage[2:].isdigit():
        return int(stage[2:])
    return 0


def resolve_ninja_effects(defn: dict[str, Any], awakening_stage: str) -> tuple[list[dict[str, Any]], set[str]]:
    base_effects = list(defn.get('talent', {}).get('effects', []))
    groups: dict[str, list[dict[str, Any]]] = {}
    max_stage = stage_num(awakening_stage)

    for aw in sorted(defn.get('talent_awakenings', []), key=lambda x: stage_num(x.get('stage'))):
        if stage_num(aw.get('stage')) > max_stage:
            continue
        for op in aw.get('operations', []):
            typ = op.get('type')
            gid = op.get('group_id')
            if typ == 'ADD_EFFECT_GROUP':
                groups[gid] = list(op.get('effects', []))
            elif typ == 'REPLACE_EFFECT_GROUP':
                groups[gid] = list(op.get('effects', []))
            elif typ == 'REMOVE_EFFECT_GROUP':
                groups.pop(gid, None)
            elif typ == 'PATCH_SKILL':
                pass

    effects = base_effects + [e for group in groups.values() for e in group]
    return effects, {e['id'] for e in effects}


def target_candidates(target: dict[str, Any], source: dict[str, Any], actors: list[dict[str, Any]]):
    side = target['side']
    if side == 'SELF':
        cands = [source]
    elif side == 'ALLY':
        cands = [a for a in actors if a.get('team') == source.get('team')]
        if not target.get('include_self', False):
            cands = [a for a in cands if a['actor_id'] != source['actor_id']]
    elif side == 'ENEMY':
        cands = [a for a in actors if a.get('team') != source.get('team')]
    else:
        cands = []

    roles = set(target.get('roles', []))
    if roles:
        cands = [a for a in cands if a.get('role') in roles]
    natures = set(target.get('natures', []))
    if natures:
        cands = [a for a in cands if a.get('nature') in natures]
    combat_types = set(target.get('combat_types', target.get('combatTypes', [])))
    if combat_types:
        cands = [a for a in cands if a.get('combat_type') in combat_types]
    char_ids = set(target.get('character_ids', target.get('characterIds', [])))
    if char_ids:
        cands = [a for a in cands if a.get('character_id') in char_ids]
    if target.get('is_main_character') is True:
        cands = [a for a in cands if a.get('is_main_character') is True]
    return cands


def apply_effect(effect: dict[str, Any], source: dict[str, Any], actors: list[dict[str, Any]], out: dict[str, Any]):
    if effect.get('trigger') != 'ALWAYS':
        out['excluded_triggers'][effect.get('trigger', 'UNKNOWN')] += 1
        return

    selection = effect.get('target', {}).get('selection', 'ALL')
    if selection in ('HIGHEST', 'LOWEST'):
        out['unresolved'].append({'effect_id': effect['id'], 'reason': 'RANKING_SELECTOR'})
        return
    if selection == 'RANDOM':
        out['unresolved'].append({'effect_id': effect['id'], 'reason': 'RANDOM_SELECTOR'})
        return

    cands = target_candidates(effect['target'], source, actors)
    for actor in cands:
        for action in effect.get('actions', []):
            typ = action.get('type')
            if typ == 'MODIFY_STAT':
                key = (actor['actor_id'], action['stat_id'], action['operation'])
                out['totals'][key] += action['value']
                out['ledger'].append({
                    'actor_id': actor['actor_id'],
                    'stat_id': action['stat_id'],
                    'operation': action['operation'],
                    'value': action['value'],
                    'source_effect_id': effect['id'],
                    'stacking_rule': action.get('stacking_rule'),
                    'cap_policy': action.get('cap_policy')
                })
                if action.get('cap_policy') == 'CAN_EXCEED_CAP':
                    out['cap_bypass'][(actor['actor_id'], action['stat_id'])] += action['value']
            elif typ == 'ADD_IMMUNITY':
                out['immunities'].append({
                    'actor_id': actor['actor_id'],
                    'mechanic_id': action.get('mechanic_id'),
                    'value': action.get('value'),
                    'source_effect_id': effect['id']
                })
            else:
                # Static v0.1 deliberately does not pretend to resolve other action types.
                out['unresolved'].append({'effect_id': effect['id'], 'reason': f'ACTION_{typ}'})


def new_output():
    return {
        'totals': defaultdict(float),
        'cap_bypass': defaultdict(float),
        'ledger': [],
        'immunities': [],
        'unresolved': [],
        'excluded_triggers': defaultdict(int),
        'active_effect_ids': set(),
    }


def evaluate_ninja_test(test: dict[str, Any]) -> dict[str, Any]:
    defn = load_json(test['definition'])
    effects, active_ids = resolve_ninja_effects(defn, test.get('awakening_stage', 'BASE'))
    actors = test['actors']
    source = next(a for a in actors if a['actor_id'] == test['source_actor_id'])
    out = new_output(); out['active_effect_ids'] = active_ids
    for effect in effects:
        apply_effect(effect, source, actors, out)
    return out


def owner_actor(actor_id: str):
    return {'actor_id': actor_id, 'team': 'A', 'role': 'SUPPORT', 'nature': 'NONE', 'character_id': 'test:owner'}


def add_piece_stats(piece: dict[str, Any], actor_id: str, out: dict[str, Any]):
    for stat in piece.get('stats', []):
        key = (actor_id, stat['stat_id'], 'ADD_FLAT')
        out['totals'][key] += stat['value']
        out['ledger'].append({
            'actor_id': actor_id,
            'stat_id': stat['stat_id'],
            'operation': 'ADD_FLAT',
            'value': stat['value'],
            'source_piece_id': piece['id'],
            'stacking_rule': 'ADDITIVE',
            'cap_policy': None
        })


def evaluate_accessory_test(test: dict[str, Any]) -> dict[str, Any]:
    defn = load_json(test['definition'])
    selected = set(test['equipped_piece_ids'])
    out = new_output(); actor = owner_actor(test['owner_actor_id'])
    pieces_by_id = {p['id']: p for p in defn['pieces']}
    for pid in selected:
        add_piece_stats(pieces_by_id[pid], actor['actor_id'], out)

    selected_slots = {pieces_by_id[pid]['slot'] for pid in selected}
    for pair in defn.get('pair_bonuses', []):
        if set(pair['required_slots']).issubset(selected_slots):
            for effect in pair.get('effects', []):
                out['active_effect_ids'].add(effect['id'])
                apply_effect(effect, actor, [actor], out)
    full = defn.get('full_set_bonus')
    if full and len(selected) >= full.get('required_pieces', 8):
        for effect in full.get('effects', []):
            out['active_effect_ids'].add(effect['id'])
            apply_effect(effect, actor, [actor], out)
    return out


def evaluate_equipment_test(test: dict[str, Any]) -> dict[str, Any]:
    defn = load_json(test['definition'])
    selected = set(test['equipped_piece_ids'])
    out = new_output(); actor = owner_actor(test['owner_actor_id'])
    pieces_by_id = {p['id']: p for p in defn['pieces']}
    for pid in selected:
        add_piece_stats(pieces_by_id[pid], actor['actor_id'], out)
    count = len(selected)
    for bonus in defn.get('set_bonuses', []):
        if count >= bonus['required_pieces']:
            for effect in bonus.get('effects', []):
                out['active_effect_ids'].add(effect['id'])
                apply_effect(effect, actor, [actor], out)
    return out


def evaluate_resolution_test(test: dict[str, Any]) -> dict[str, Any]:
    defn = load_json(test['definition'])
    effects, active_ids = resolve_ninja_effects(defn, test.get('awakening_stage', 'BASE'))
    out = new_output(); out['active_effect_ids'] = active_ids
    return out


def assert_test(test: dict[str, Any], out: dict[str, Any]):
    failures = []
    for a in test.get('assertions', []):
        typ = a['type']
        actual = None
        if typ == 'STAT_TOTAL':
            actual = out['totals'].get((a['actor_id'], a['stat_id'], a['operation']), 0)
        elif typ == 'CAP_BYPASS_TOTAL':
            actual = out['cap_bypass'].get((a['actor_id'], a['stat_id']), 0)
        elif typ == 'EXCLUDED_TRIGGER_COUNT':
            actual = out['excluded_triggers'].get(a['trigger'], 0)
        elif typ == 'UNRESOLVED_EFFECT_COUNT':
            actual = sum(1 for u in out['unresolved'] if u['reason'] == a['reason'])
        elif typ == 'EFFECT_ACTIVE':
            actual = a['effect_id'] in out['active_effect_ids']
        else:
            failures.append(f"Unknown assertion type {typ}")
            continue
        if actual != a['expected']:
            failures.append(f"{typ} expected {a['expected']!r}, got {actual!r}: {a}")
    return failures


def serializable(out: dict[str, Any]) -> dict[str, Any]:
    totals = [
        {'actor_id': k[0], 'stat_id': k[1], 'operation': k[2], 'value': v}
        for k, v in sorted(out['totals'].items())
    ]
    caps = [
        {'actor_id': k[0], 'stat_id': k[1], 'value': v}
        for k, v in sorted(out['cap_bypass'].items())
    ]
    return {
        'totals': totals,
        'cap_bypass_totals': caps,
        'ledger': out['ledger'],
        'immunities': out['immunities'],
        'unresolved': out['unresolved'],
        'excluded_triggers': dict(out['excluded_triggers']),
        'active_effect_ids': sorted(out['active_effect_ids'])
    }


def run_one(path: Path):
    test = json.loads(path.read_text(encoding='utf-8'))
    kind = test['kind']
    if kind == 'STATIC_NINJA_TALENT':
        out = evaluate_ninja_test(test)
    elif kind == 'STATIC_ACCESSORY_LOADOUT':
        out = evaluate_accessory_test(test)
    elif kind == 'STATIC_EQUIPMENT_LOADOUT':
        out = evaluate_equipment_test(test)
    elif kind == 'AWAKENING_RESOLUTION':
        out = evaluate_resolution_test(test)
    else:
        raise ValueError(f'Unsupported test kind {kind}')
    failures = assert_test(test, out)
    return test, out, failures


def main():
    test_paths = sorted(p for p in (ROOT / 'data/tests').rglob('*.json') if p.name != 'reference-test-report.json')
    report = {'tests': [], 'passed': 0, 'failed': 0}
    for path in test_paths:
        test, out, failures = run_one(path)
        entry = {
            'id': test['id'],
            'path': str(path.relative_to(ROOT)),
            'status': 'PASS' if not failures else 'FAIL',
            'failures': failures,
            'result': serializable(out)
        }
        report['tests'].append(entry)
        if failures: report['failed'] += 1
        else: report['passed'] += 1
        print(f"{entry['status']:4} {test['id']}")
        for f in failures:
            print('   ', f)

    report_path = ROOT / 'data/tests/reference-test-report.json'
    report_path.write_text(json.dumps(report, indent=2, ensure_ascii=False) + '\n', encoding='utf-8')
    print(f"\n{report['passed']} passed, {report['failed']} failed")
    print(f"Report: {report_path}")
    return 1 if report['failed'] else 0


if __name__ == '__main__':
    raise SystemExit(main())
