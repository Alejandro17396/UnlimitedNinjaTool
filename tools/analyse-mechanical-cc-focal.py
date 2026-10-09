"""Focused B-policy experiment. Reuses frozen v4 math; never writes app/catalogue data."""
import argparse
import copy
import hashlib
import importlib.util
import itertools
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
POLICY = 'cc-adaptive-B-focal-v6-20261009'
DIAGNOSTIC = ROOT / 'target/mechanical-cc-calibration-validated-20261009/mechanical-cc-diagnostic.json'


def load_v4(name):
    spec = importlib.util.spec_from_file_location(name, ROOT / 'tools/analyse-mechanical-cc-adaptive.py')
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


legacy = load_v4('cc_v4_original')
m = load_v4('cc_v5_math')
WEIGHTS = m.SCENARIOS['B_breadth']
BOOST_WEIGHTS = m.BOOST_SCENARIOS['B_breadth']
original_classified = m.classified


def norm(x, values, categorical=False):
    if categorical or x is None or not values or max(values) - min(values) <= m.EPS:
        return legacy.norm(x, values, categorical)
    median = m.quantile(values, .5)
    scale = median if median > m.EPS else m.quantile([v for v in values if v > m.EPS], .5)
    h = m.NUMERIC_CONTRAST_PRIOR * (scale or 0)
    if h <= m.EPS:
        return legacy.norm(x, values, categorical)
    # Uniform-kernel ECDF: equal inputs remain equal; nearby numeric measurements
    # vary continuously instead of jumping over a dense tie cluster. Units/scale
    # invariance and the existing 70/30, shrinkage and contrast policy are retained.
    q = sum(max(0., min(1., .5 + (x-v)/(2*h))) for v in values) / len(values)
    r = (len(values) * q + 1.5) / (len(values) + 3)
    if median <= m.EPS:
        return r
    spread = m.quantile(values, .75) - m.quantile(values, .25)
    contrast = spread / (spread + m.NUMERIC_CONTRAST_PRIOR * abs(median))
    r = .5 + contrast * (r-.5)
    return .7*r + .3*x/(x+median)


m.norm = norm


def slots(apps):
    groups = {}
    seen = set()
    for a in apps:
        effect = a['atom']['provenance']['effect_id']
        if effect in seen:
            raise ValueError('Repeated effect identity: do not infer independent attempts')
        seen.add(effect)
        av = a['atom']['availability']
        if 'chance' in av and av.get('chance_scope') != 'PER_ACTIVATION':
            raise ValueError('Unknown proc scope: retain the condition without inventing a probability')
        if a['attempt'].get('choice'):
            group = a.get('choice_group') or {}
            if group.get('relation') != 'INDEPENDENT' or group.get('scope') != 'PER_ACTIVATION':
                raise ValueError('Unknown OR relationship or choice scope')
        key = (a['attempt'].get('choice') or {}).get('group_id', a['atom']['provenance']['effect_id'])
        groups.setdefault(key, []).append(a)
    for group in groups.values():
        modes = {a['attempt']['application']['type'] for a in group}
        if not modes <= {'DIRECT', 'RATE_BASED'} or len(modes) != 1:
            raise ValueError('Unknown mechanism or mixed-mechanism OR: retain evidence without a synthetic rate')
    return list(groups.values())


def subsets(groups, include_empty=False):
    for mask in range(0 if include_empty else 1, 1 << len(groups)):
        yield [a for i, group in enumerate(groups) if mask & (1 << i) for a in group]


def focuses(apps):
    """Only homogeneous mechanisms per primary focus, whole OR groups retained."""
    groups = slots(apps)
    for mode in ('RATE_BASED', 'DIRECT'):
        yield from subsets([g for g in groups if g[0]['attempt']['application']['type'] == mode])


def attach(w, ctx, all_apps, chosen, extras):
    # v4 computes complement quality. Restrict eligible bonus to this coherent subset;
    # retain all other effects in full source evidence (not silently deleted).
    out = m.attach_complements(copy.deepcopy(w), ctx, chosen + extras, chosen)
    out['skill_applications'] = m.skill_records(all_apps)
    for record, app in zip(out['skill_applications'], all_apps):
        record.update(status_id=app['status_id'], function=app['function'], mechanics=app['mechanics'])
    out['excluded_complement_effects'] = sorted(
        a['atom']['provenance']['effect_id'] for a in all_apps
        if a['atom']['provenance']['effect_id'] not in set(out['portfolio_effects'])
        and a['atom']['provenance']['effect_id'] not in {a['atom']['provenance']['effect_id'] for a in extras})
    # Reserve X uniformly, including exclusively DIRECT. Its absence is a real zero,
    # not a reason to redistribute it and penalize later addition of a weak extra.
    return out


def app_witnesses(data, stage):
    result, uncertainties = [], []
    for c in data['candidates']:
        if c['stage'] != stage:
            continue
        for ctx in c['contexts']:
            grouped = {}
            for a in ctx['application']['applications']:
                ab = a['atom']['unit']['ability']
                key = (ab.get('skill_id', ab['kind']), a['attempt']['variant'])
                grouped.setdefault(key, []).append(a)
            for key, apps in grouped.items():
                try:
                    primary_options = list(focuses(apps))
                except ValueError as e:
                    uncertainties.append(dict(id=c['entity']['id'], ability=key, reason=str(e),
                                              skill_applications=m.skill_records(apps)))
                    continue
                dims = dict(roles=['SUPPORT', 'ASSAULTER', 'VANGUARD'], genders=['MALE', 'FEMALE'],
                            natures=['NONE', 'FIRE', 'WATER', 'WIND', 'EARTH', 'THUNDER'])
                dims = {k: v for k, v in dims.items() if any(a['target'].get(k) for a in apps)}
                enemies = [dict(zip(dims, values)) for values in itertools.product(*dims.values())]
                for chosen in primary_options:
                    ids = {a['atom']['provenance']['effect_id'] for a in chosen}
                    remaining = [a for a in apps if a['atom']['provenance']['effect_id'] not in ids]
                    # A complement frontier is necessary too: adding a lower-quality extra
                    # must not dilute the mean quality of an existing complement.
                    extra_options = list(subsets(slots(remaining), include_empty=True))
                    floor = m.global_floor_witness(c['entity'], stage, ctx, key, chosen)
                    base_rows = [floor] if floor else []
                    seen = set()
                    for enemy in enemies:
                        w = m.make_witness(c['entity'], stage, ctx, key, chosen, enemy)
                        if w:
                            signature = tuple(a['effect'] for a in w['applications'])
                            if signature not in seen:
                                base_rows.append(w)
                                seen.add(signature)
                    for w in base_rows:
                        for extras in extra_options:
                            result.append(attach(w, ctx, apps, chosen, extras))
    return result, uncertainties


def classified(score, population, stable=True, stable_high=True):
    out = original_classified(score, population, stable, stable_high)
    p = m.stats(population)
    # Central contrast suppression remains intact. For a robust tail it was a second,
    # redundant veto: global IQR capped even an arbitrarily strong balanced candidate.
    raw_rank = (len(population) * m.midrank(score, population) + 1.5) / (len(population) + 3)
    tail_gap = score - (p['q3'] or 0)
    meaningful = tail_gap > m.SCORE_CONTRAST_PRIOR * abs(p['median'] or 0) + m.EPS
    exceptional = (len(population) > 3 and raw_rank >= m.THRESHOLDS[-1] - m.EPS
                   and out.get('robust', False) and meaningful and stable and stable_high)
    if exceptional:
        out['band'] = 'Exceptional'
    out.update(tail_percentile=raw_rank, tail_gap=tail_gap,
               meaningful_tail=meaningful, exceptional_tail_qualified=exceptional)
    return out


m.classified = classified


def boost_routes(data, stage):
    original = m.boosts(data, stage)
    contexts = {c['entity']['id']: next(w['cc'] for w in c['witnesses'] if w.get('cc') and w['cc']['boost_present'])
                for c in data['boost_queries'][('BASE', 'MAX').index(stage)]['cards']}
    available, potential = [], []
    for row in original:
        ctx = contexts[row['id']]
        eligible = [c for c in ctx['boost']['contributions']
                    if c['compatibility'] in ('APPLICABLE', 'POTENTIAL', 'CONDITIONAL')]
        if row['ready_points'] > 0:
            ready = [c for c in eligible if c['opening'] and c['compatibility'] == 'APPLICABLE']
            targets = [c['atom']['recipients']['selector'] for c in ready]
            x = copy.deepcopy(row)
            x.update(route='AVAILABLE', conditional=False, availability=1., targets=targets,
                     evidence=ready, documented_evidence=[], certifies_available_minimum=True)
            # Only the reachable opening contributions belong to this witness.
            x['enemy_scope'] = min((m.scope(t) for t in targets if t['side'] == 'ENEMY'), default=2)
            available.append(x)
        conditional = [c for c in eligible if not c['opening'] or c['compatibility'] != 'APPLICABLE']
        doc = ctx['documented_boosts']
        if conditional or doc:
            x = copy.deepcopy(row)
            values = [abs(c['atom'].get('value', 0)) for c in conditional] + [e['points'] for e in doc]
            if max(values, default=0) <= 0:
                continue
            targets = [c['atom']['recipients']['selector'] for c in conditional] + [e['target'] for e in doc]
            x.update(route='POTENTIAL', magnitude=max(values), ready_points=0., conditional=True,
                     availability=float(bool(doc) or any(c['opening'] for c in conditional)),
                     targets=targets, evidence=conditional, documented_evidence=doc,
                     certifies_available_minimum=False)
            x['enemy_scope'] = min((m.scope(t) for t in targets if t['side'] == 'ENEMY'), default=2)
            x['condition_kind'] = 'EVENT' if not x['availability'] else 'OPPONENT_SELECTOR'
            potential.append(x)
    return dict(available=available, potential=potential)


def evaluate_boost(routes, references):
    # Both components AND Score references are homogeneous by availability route.
    return {route: m.evaluate_boost(routes[route], references[route], BOOST_WEIGHTS)
            for route in ('available', 'potential')}


def satisfies_boost_minimum(row, band):
    return (row['witness'].get('certifies_available_minimum', False)
            and row['ready_pair_supported'] and row['classification']['band'] in m.BANDS
            and m.BANDS.index(row['classification']['band']) >= m.BANDS.index(band))


def compare(old, new):
    prior = {r['witness']['id']: r for r in old['rows']}
    return [dict(id=r['witness']['id'], name=r['witness']['name'],
                 old_score=prior.get(r['witness']['id'], {}).get('score'), new_score=r['score'],
                 old_band=prior.get(r['witness']['id'], {}).get('classification', {}).get('band'),
                 new_band=r['classification']['band'], mode=r['witness'].get('mode'),
                 percentile=r['classification']['percentile']) for r in new['rows']]


def fixture(data, name, definitions, growth=46., speed=116., agility=60.):
    # Synthetic complete skill context, not a graft of feature maxima onto another skill.
    template = next(c for c in data['candidates'] if c['stage'] == 'MAX'
                    and c['entity']['name'] == 'Shikamaru Nara')
    c = copy.deepcopy(template)
    c['entity'] = dict(id='synthetic:' + name, name='SYNTH ' + name)
    ctx = c['contexts'][0]
    c['contexts'] = [ctx]
    ctx['source_nature'] = 'WATER'
    ctx['application']['role'] = 'SUPPORT'
    ctx['application']['agility'] = dict(value=growth * 1000, growth=growth)
    originals = ctx['application']['applications']
    aa, rates = [], []
    for i, spec in enumerate(definitions):
        a = copy.deepcopy(originals[0])
        effect = f'synthetic:{name}:effect:{i}'
        a['atom']['provenance'] = dict(effect_id=effect, action_index=0, source_text='TEST_ONLY coherent fixture')
        a['atom']['unit']['ability'] = dict(kind='SKILL', skill_id='synthetic:' + name)
        a['attempt'].update(variant='PUBLISHED_UNSPECIFIED', application=dict(type=spec['mode']))
        a['attempt'].pop('choice', None)
        a['choice_group'] = None
        a['status_name'] = f'TEST CC {i}'
        a['status_id'] = f'status:synthetic:{name}:{i}'
        a['removal_policy'] = 'UNCLEANSABLE' if spec.get('persistent', True) else 'CLEANSABLE'
        a['duration_rounds'] = spec.get('duration', 2)
        a['target'].update(selection=spec.get('selection', 'ALL'), quantity=spec.get('quantity'),
                           natures=spec.get('natures', []), roles=spec.get('roles', []))
        a['atom']['availability'] = dict(trigger='ON_SKILL', level='EVENT', resolution_timing='IMMEDIATE')
        if 'proc' in spec:
            a['atom']['availability'].update(chance=spec['proc'], chance_scope='PER_ACTIVATION')
        if spec['mode'] == 'RATE_BASED':
            a['attempt']['application']['base_points'] = spec['rate']
            rates.append(dict(effect_id=effect, action_index=0, nominal_points=float(spec['rate'])))
        a['attempt']['evidence'] = [dict(knowledge='TEST_ONLY', source='temporary synthetic context', locator=effect)]
        a['atom']['signal'].update(cc_attempt=copy.deepcopy(a['attempt']), status_id=a['status_id'],
                                 removal_policy=a['removal_policy'], duration_rounds=a['duration_rounds'])
        aa.append(a)
    mods = []
    for stat, value in [('stat:speed', speed), ('stat:agility', agility)]:
        mods.append(dict(opening=True, compatibility='APPLICABLE', atom=dict(value=value,
                    provenance=dict(effect_id='synthetic:opening:' + stat, action_index=0),
                    signal=dict(stat_id=stat, operation='ADD_PERCENT_POINTS'))))
    ctx['application'].update(applications=aa, opening_modifiers=mods)
    ctx['own_rates'] = rates
    return dict(candidates=[c])


def rate(n=1, points=90, **kw):
    return [dict(mode='RATE_BASED', rate=points, **kw) for _ in range(n)]


def direct(n=1, **kw):
    return [dict(mode='DIRECT', **kw) for _ in range(n)]


def run(data):
    old_apps = {s: legacy.app_witnesses(data, s) for s in ('BASE', 'MAX')}
    old_boost = {s: legacy.boosts(data, s) for s in ('BASE', 'MAX')}
    extracted = {s: app_witnesses(data, s) for s in ('BASE', 'MAX')}
    apps = {s: extracted[s][0] for s in extracted}
    boost = {s: boost_routes(data, s) for s in ('BASE', 'MAX')}
    result = dict(policy=POLICY, integrated=False, approved_weights='B_breadth', approved_adjustments=False,
                  proposed_adjustments=['homogeneous_DIRECT_focus', 'complement_frontier_fixed_budget',
                                        'robust_tail_without_double_contrast', 'separate_boost_references',
                                        'continuous_numeric_midrank'],
                  application_weights=WEIGHTS, boost_weights=BOOST_WEIGHTS, reference_stage='MAX', stages={},
                  uncertainties={s: extracted[s][1] for s in extracted})
    for stage in ('BASE', 'MAX'):
        old = legacy.evaluate_apps(old_apps[stage], old_apps['MAX'], WEIGHTS)
        new = m.evaluate_apps(apps[stage], apps['MAX'], WEIGHTS)
        old_b = legacy.evaluate_boost(old_boost[stage], old_boost['MAX'], BOOST_WEIGHTS)
        new_b = evaluate_boost(boost[stage], boost['MAX'])
        result['stages'][stage] = dict(original_application=old, application=new,
                 application_changes=compare(old, new), original_boost=old_b, boost=new_b,
                 boost_changes={k: compare(old_b, v) for k, v in new_b.items()})
    base = result['stages']['MAX']['application']
    tests = {
        'DIRECT_global_RATE_limited': direct() + rate(selection='RANDOM', quantity=1),
        'DIRECT_limited_RATE_global': direct(selection='RANDOM', quantity=1) + rate(),
        'DIRECT_global_RATE_limited_proc35': direct() + rate(selection='RANDOM', quantity=1, proc=35),
        'DIRECT_limited_proc35_RATE_global': direct(selection='RANDOM', quantity=1, proc=35) + rate(),
        'DIRECT_two_global_RATE_limited': direct(2) + rate(selection='RANDOM', quantity=1),
        'DIRECT_qualified_RATE_limited': direct(natures=['WATER']) + rate(selection='RANDOM', quantity=1),
        'balanced4_rate130': rate(4, 130),
        'balanced6_rate180': rate(6, 180),
        'isolated_rate10000': rate(1, 10000, selection='RANDOM', quantity=1, persistent=False),
        'isolated_count100': rate(100, 90, selection='RANDOM', quantity=1, persistent=False),
    }
    result['synthetics'] = {}
    for name, defs in tests.items():
        # Counting 100 identical slots does not require enumerating 2^100 subsets:
        # the isolated-count fixture is retained as one coherent aggregate vector.
        if name == 'isolated_count100':
            added = [m.synthetic_app(apps['MAX'][0], name, 100, 90, persistence=0., scope_level=0)]
            added[0].update(skill_applications=[], portfolio_effects=[], complements=[],
                            synthetic_definition='TEST_ONLY aggregate: 100 independent limited cleansable attempts')
        else:
            f = fixture(data, name, defs, growth=90 if name.startswith('balanced') else 46,
                        speed=180 if name.startswith('balanced') else 116)
            added, unknown = app_witnesses(f, 'MAX')
            assert not unknown
        pool = apps['MAX'] + added
        after = m.evaluate_apps(pool, pool, WEIGHTS)
        result['synthetics'][name] = dict(inputs=defs, rows=[r for r in after['rows'] if r['witness']['id'].startswith('synthetic:')],
             changes=compare(base, after), reference_scores=after['reference_scores'])
        if name.startswith('balanced'):
            legacy_added = legacy.app_witnesses(f, 'MAX')
            old_pool = old_apps['MAX'] + legacy_added
            old = legacy.evaluate_apps(old_pool, old_pool, WEIGHTS)
            result['synthetics'][name]['original'] = [r for r in old['rows'] if r['witness']['id'].startswith('synthetic:')]
    result['pool_cases'] = {}
    stronger, _ = app_witnesses(fixture(data, 'strong-peak', rate(6, 220), growth=110, speed=220), 'MAX')
    peers = []
    for i in range(5):
        peer, _ = app_witnesses(fixture(data, f'strong-peer-{i}', rate(4, 120), growth=65, speed=150), 'MAX')
        peers += peer
    first_two = {w['id'] for w in peers[:1]} | {next(w['id'] for w in peers if w['id'] != peers[0]['id'])}
    pool_inputs = {'three_balanced': stronger + [w for w in peers if w['id'] in first_two],
                   'strong_existing_pool': apps['MAX'] + peers + stronger}
    tied, _ = app_witnesses(fixture(data, 'tied', rate(4, 130)), 'MAX')
    ties = []
    for i in range(30):
        for w in tied:
            w = copy.deepcopy(w); w.update(id=f'synthetic:tie:{i}', name=f'SYNTH tie {i}')
            ties.append(w)
    pool_inputs['thirty_tied'] = ties
    pool_inputs['mostly_tied_plus_peak'] = ties + stronger
    for name, pool in pool_inputs.items():
        result['pool_cases'][name] = m.evaluate_apps(pool, pool, WEIGHTS)
    # Small evolution and isolated conditional extremes: all remain temporary.
    result['sensitivity'] = {}
    near, _ = app_witnesses(fixture(data, 'near-existing', rate(2, 100.001), growth=46, speed=211), 'MAX')
    for name, added in [('one_near_existing', near)]:
        after = m.evaluate_apps(apps['MAX'] + added, apps['MAX'] + added, WEIGHTS)
        result['sensitivity'][name] = dict(changes=compare(base, after), reference_scores=after['reference_scores'])
    perturbed = copy.deepcopy(apps['MAX'])
    for w in perturbed:
        if w['rate'] is not None: w['rate'] += .001
    after = m.evaluate_apps(perturbed, perturbed, WEIGHTS)
    result['sensitivity']['rate_plus_001'] = dict(changes=compare(base, after), reference_scores=after['reference_scores'])
    for name in ('Indra&Ashura', 'Daiguren Toshiro', 'Mitarashi Anko'):
        perturbed = copy.deepcopy(apps['MAX'])
        for w in perturbed:
            if w['name'] == name and w['rate'] is not None: w['rate'] += .001
        after = m.evaluate_apps(perturbed, perturbed, WEIGHTS)
        result['sensitivity']['single_rate_001:' + name] = dict(changes=compare(base, after), reference_scores=after['reference_scores'])
    original_routes = boost['MAX']
    extreme = copy.deepcopy(original_routes['potential'][0])
    extreme.update(id='synthetic:conditional5000', name='SYNTH conditional5000', magnitude=5000., enemy_scope=0,
                   conditional=True, ready_points=0., certifies_available_minimum=False)
    changed = dict(available=original_routes['available'], potential=original_routes['potential'] + [extreme])
    result['conditional_extreme'] = evaluate_boost(changed, changed)
    # Preserve the established period policy; availability routes have their own
    # relevant MAX populations in both benchmark modes. No personal builds read.
    metadata = {}
    for path in (ROOT / 'data/intake/package/content').glob('*.json'):
        entity = json.loads(path.read_text(encoding='utf-8'))
        if entity.get('kind') == 'ninja_definition':
            metadata[entity['id']] = [entity.get('release_year'), entity.get('release_month')]
    recent = {key for key, date in metadata.items() if (date[0] or 0) >= 2023}
    recent_apps = [w for w in apps['MAX'] if w['id'] in recent]
    recent_boost = {route: [w for w in rows if w['id'] in recent] for route, rows in boost['MAX'].items()}
    result['release_metadata_sha256'] = hashlib.sha256(json.dumps(metadata, sort_keys=True).encode()).hexdigest()
    result['period_checks'] = dict(released_since=2023,
        FULL_CATALOGUE=dict(application=m.evaluate_apps(recent_apps, apps['MAX'], WEIGHTS),
                            boost=evaluate_boost(recent_boost, boost['MAX'])),
        SELECTED_PERIOD=dict(application=m.evaluate_apps(recent_apps, recent_apps, WEIGHTS),
                             boost=evaluate_boost(recent_boost, recent_boost)))
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('output', type=Path, help='New target directory only')
    parser.add_argument('--hard-midrank', action='store_true', help='Reproduce the v5 unsmoothed numerical ablation')
    args = parser.parse_args()
    out = args.output.resolve()
    if out.exists() or not out.is_relative_to(ROOT / 'target'):
        raise SystemExit('Refusing overwrite or output outside target')
    raw = DIAGNOSTIC.read_bytes()
    if args.hard_midrank:
        m.norm = legacy.norm
    result = run(json.loads(raw))
    result['numeric_rank_policy'] = 'HARD_MIDRANK' if args.hard_midrank else 'UNIFORM_KERNEL_ECDF_5_PERCENT_SCALE'
    result.update(source=str(DIAGNOSTIC.relative_to(ROOT)), source_sha256=hashlib.sha256(raw).hexdigest())
    out.mkdir(parents=True)
    (out / 'focal.json').write_text(json.dumps(result, indent=2, ensure_ascii=False, allow_nan=False) + '\n', encoding='utf-8')
    print(json.dumps(dict(policy=POLICY, output=str(out))))


if __name__ == '__main__':
    main()
