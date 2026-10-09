"""Unified CC Boost experiment; frozen Application B v6 and catalogue remain untouched."""
import argparse
import copy
import hashlib
import importlib.util
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location('frozen_cc_B_v6', ROOT/'tools/analyse-mechanical-cc-focal.py')
f = importlib.util.module_from_spec(spec)
spec.loader.exec_module(f)
m = f.m
POLICY = 'cc-boost-unified-B-v8-experiment-20261009'
SOFT_SCORE_RANK = True
WEIGHTS = dict(magnitude=.65, coverage=.25, availability=.10)
COVERAGE_WEIGHTS = dict(receivers=.50, predicate_breadth=.25, selection_extent=.125, target_existence=.125)
ROLES = ('ASSAULTER', 'SUPPORT', 'VANGUARD')
GENDERS = ('MALE', 'FEMALE')
NATURES = ('NONE', 'FIRE', 'WATER', 'WIND', 'EARTH', 'THUNDER')
MANDATORY_ROLES = {'ASSAULTER', 'SUPPORT'}
FORMATION_RULE = 'USER_CONFIRMED_20261009: at least one ASSAULTER and SUPPORT; VANGUARD optional'
POINTS_RULE = 'USER_CONFIRMED_INITIAL_CC_GUIDE: +d Control Rate and -d CC Resistance provide equivalent nominal points on a compatible RATE_BASED attempt; not universal coverage or final chance'


def wildcard(t, key, universe):
    return not t.get(key) or set(t[key]) >= set(universe)


def unknown_predicate(t):
    return any(t.get(k) for k in ('character_ids', 'character_group_ids', 'combat_types')) or t.get('is_main_character') is not None


def guaranteed_enemy_exists(t):
    if unknown_predicate(t) or not wildcard(t, 'genders', GENDERS) or not wildcard(t, 'natures', NATURES):
        return False
    return wildcard(t, 'roles', ROLES) or bool(set(t.get('roles', [])) & MANDATORY_ROLES)


def predicate_breadth(t):
    """Cardinality of canonical predicate classes, NOT probability or team fraction.

    Unknown identity/group predicates cannot be given an invented numerical breadth.
    Current domain Gender is Male/Female; unknown documentation is epistemic, not a third gender.
    """
    if unknown_predicate(t):
        return None
    n = 1.
    for key, universe in (('roles', ROLES), ('genders', GENDERS), ('natures', NATURES)):
        n *= len(set(t.get(key) or universe) & set(universe)) / len(universe)
    return n


def extent(t):
    return 2 if t['selection'] == 'ALL' else (1 if (t.get('quantity') or 1) > 1 else 0)


def enemy_target(row):
    targets = [t for t in row['targets'] if t['side'] == 'ENEMY']
    return targets[0] if targets else None


def annotate(row):
    row = copy.deepcopy(row)
    target = enemy_target(row)
    # Current catalogue has one compatible reduction clause per restricted source.
    # Different non-coexisting selectors must become distinct witnesses, never a merged max.
    if target and any(t != target for t in row['targets'] if t['side'] == 'ENEMY'):
        raise ValueError('Multiple enemy selectors require separate coherent witnesses')
    stat_ids = {c['atom']['signal'].get('stat_id') for c in row.get('evidence', [])}
    stat_ids |= {e.get('stat_id') for e in row.get('documented_evidence', [])}
    unit = row.get('magnitude_unit', 'CONFIRMED_NOMINAL_POINTS')
    if stat_ids and not stat_ids <= {'stat:control_rate', 'stat:control_resistance'}:
        unit = 'UNRESOLVED_STAT_MECHANISM'
    row.update(mechanism='ENEMY_CC_RES_DOWN' if target else 'ALLY_CONTROL_RATE_UP',
               magnitude_unit=unit, stat_ids=sorted(stat_ids),
               target_exists=guaranteed_enemy_exists(target) if target else True,
               predicate_breadth=predicate_breadth(target) if target else 1.,
               selection_extent=extent(target) if target else 2,
               temporal_initial=bool(row['availability']),
               ally_preparable=not bool(target),
               former_route=row.get('route'),
               certainty='DECLARATIVE_CAPABILITY_NOT_FINAL_SUCCESS')
    row.pop('certifies_available_minimum', None)
    return row


def extract(data, stage):
    routes = f.boost_routes(data, stage)
    rows = [annotate(r) for r in routes['available'] + routes['potential']]
    return rows


def reference_values(rows, field):
    caps = {}
    for row in rows:
        value = row[field]
        caps[row['id']] = max(value, caps.get(row['id'], value))
    return list(caps.values())


def score_rank(score, population):
    # A tiny perturbation must not jump above a large group of tied total Scores.
    # The bandwidth reuses the existing 1% Score contrast prior, not a game threshold.
    median = m.quantile(population, .5) or 0.
    h = m.SCORE_CONTRAST_PRIOR * abs(median)
    if h <= m.EPS:
        return m.midrank(score, population)
    return sum(max(0., min(1., .5+(score-v)/(2*h))) for v in population) / len(population)


def classified(score, population, stable=True, stable_high=True):
    if not SOFT_SCORE_RANK:
        return f.classified(score,population,stable,stable_high)
    p = m.stats(population)
    q = (len(population)*score_rank(score,population)+1.5)/(len(population)+3)
    if len(population)<=3:
        return dict(band='Unbanded', confidence='SMALL_POOL', percentile=q)
    if max(population)-min(population)<=m.EPS:
        return dict(band='Moderate', confidence='ALL_TIED', percentile=.5)
    contrast=(p['iqr'] or 0)/((p['iqr'] or 0)+m.SCORE_CONTRAST_PRIOR*abs(p['median']))
    central=.5+contrast*(q-.5)
    rank=sum(central>=t-m.EPS for t in m.THRESHOLDS)
    robust=p['iqr']>m.EPS and score>p['fence']+m.EPS
    meaningful=score-p['q3']>m.SCORE_CONTRAST_PRIOR*abs(p['median'])+m.EPS
    exceptional=q>=m.THRESHOLDS[-1]-m.EPS and robust and meaningful and stable and stable_high
    if rank==4 and not exceptional:rank=3
    if rank>=3 and not stable_high:rank=2
    if exceptional:rank=4
    return dict(band=m.BANDS[rank], confidence='EXPERIMENTAL', percentile=central,
                tail_percentile=q, robust=robust, meaningful_tail=meaningful,
                exceptional_stable=stable, upper_band_stable=stable_high,
                rank_policy='CONTINUOUS_SCORE_RANK_SAME_1_PERCENT_PRIOR')


def evaluate(rows, benchmark):
    def known(r):
        return r['magnitude_unit'] == 'CONFIRMED_NOMINAL_POINTS' and r['predicate_breadth'] is not None
    good = [r for r in benchmark if known(r)]
    if not good:
        raise ValueError('No homogeneous known-magnitude reference; do not fabricate bands')
    refs = {k: reference_values(good, k) for k in ('magnitude', 'eligible_fraction', 'predicate_breadth', 'selection_extent')}

    def score(r, weights):
        details = dict(receivers=m.norm(r['eligible_fraction'], refs['eligible_fraction']),
                       predicate_breadth=m.norm(r['predicate_breadth'], refs['predicate_breadth']),
                       selection_extent=m.norm(r['selection_extent'], refs['selection_extent'], True),
                       target_existence=float(r['target_exists']))
        coverage = sum(COVERAGE_WEIGHTS[k]*v for k, v in details.items())
        comp = dict(magnitude=m.norm(r['magnitude'], refs['magnitude']), coverage=coverage,
                    availability=float(r['temporal_initial']))
        total, effective, parts = m.weighted(comp, weights)
        return dict(witness=r, score=total, components=comp, coverage_components=details,
                    contributions=parts, effective_weights=effective)

    def select(pool, weights):
        chosen = {}
        for row in pool:
            if not known(row): continue
            result = score(row, weights)
            if row['id'] not in chosen or result['score'] > chosen[row['id']]['score'] + m.EPS:
                chosen[row['id']] = result
        return chosen

    chosen, reference = select(rows, WEIGHTS), select(good, WEIGHTS)
    population = [r['score'] for r in reference.values()]
    ranks = {key: [] for key in chosen}
    for block in WEIGHTS:
        weights = dict(WEIGHTS); weights[block] = 0.
        alternative, other = select(rows, weights), select(good, weights)
        pool = [r['score'] for r in other.values()]
        for key in ranks:
            ranks[key].append(m.stability_rank(alternative[key]['score'], pool))
    for key, row in chosen.items():
        worst = min(ranks[key])
        row.update(leave_one_block_out_min_percentile=worst,
                   classification=classified(row['score'], population, worst >= .80-m.EPS, worst >= .60-m.EPS))
    unknown = [dict(witness=r, classification=dict(band='Unbanded', reason='UNKNOWN_MAGNITUDE_UNIT_OR_PREDICATE')) for r in rows if not known(r)]
    return dict(rows=sorted(chosen.values(), key=lambda r: (-r['score'], r['witness']['name'])),
                uncertainties=unknown, reference_components={k:m.stats(v) for k,v in refs.items()},
                reference_scores=m.stats(population), reference_kind='ONE_COMMON_SOURCE_POPULATION')


def matches(t, enemy):
    for key, field in (('roles', 'role'), ('genders', 'gender'), ('natures', 'nature')):
        if t.get(key) and enemy.get(field) not in t[key]: return False
    if t.get('character_ids') and enemy.get('id') not in t['character_ids']: return False
    if unknown_predicate({k:v for k,v in t.items() if k != 'character_ids'}): return False
    return True


def contains_predicate(super_t, sub_t):
    # This proof conservatively rejects unsupported identity/group/combat predicates.
    if unknown_predicate(super_t) or unknown_predicate(sub_t): return False
    return all(set(sub_t.get(k) or domain) <= set(super_t.get(k) or domain)
               for k, domain in (('roles', ROLES), ('genders', GENDERS), ('natures', NATURES)))


def possible_intersection(a, b):
    return all(set(a.get(k) or universe) & set(b.get(k) or universe)
               for k, universe in (('roles', ROLES), ('genders', GENDERS), ('natures', NATURES)))


def minimum(row, band='Minor', dealer=None, enemies=None, active_effects=()):
    """Common general band + separately proved feasibility, not a second ranking.

    Guarantees nominal benefit to at least one RATE_BASED attempt, not CC success or
    teamwide benefit. Event effects require explicit currently-active evidence.
    """
    r = row['witness']
    if row['classification']['band'] not in m.BANDS or m.BANDS.index(row['classification']['band']) < m.BANDS.index(band):
        return dict(match='NO', reason='BELOW_GENERAL_MINIMUM')
    if dealer is None:
        return dict(match='CONDITIONAL', reason='CHOOSE_COMPATIBLE_RATE_DEALER')
    if dealer.get('id') == r['id']:
        return dict(match='NO', reason='ALLY_BOOST_PROFILE_EXCLUDES_SOURCE_SELF_BONUS_IS_APPLICATION')
    rate_apps = [a for a in dealer['applications'] if a['mode'] == 'RATE_BASED']
    if not rate_apps:
        return dict(match='NO', reason='DIRECT_ONLY_RECEIVER')
    if r['mechanism'] == 'ALLY_CONTROL_RATE_UP':
        # Build Nature is selectable; fixed role/gender/identity still must match.
        eligible = any(t['side']=='ALLY' and all(not t.get(k) or dealer.get(field) in t[k]
                           for k,field in (('roles','role'),('genders','gender'),('natures','nature'),('character_ids','id')))
                       and not unknown_predicate({k:v for k,v in t.items() if k!='character_ids'})
                       and t['selection'] == 'ALL' for t in r['targets'])
        if not eligible: return dict(match='NO', reason='ALLY_BUILD_OR_SELECTOR_INCOMPATIBLE')
    if not r['temporal_initial']:
        ids = [c['atom']['provenance']['effect_id'] for c in r.get('evidence', [])]
        if not ids or not all(key in active_effects for key in ids):
            return dict(match='CONDITIONAL', reason='EVENT_EFFECT_NOT_CONFIRMED_ACTIVE')
    target = enemy_target(r)
    if target is None:
        return dict(match='CONFIRMED', reason='COMPATIBLE_PREPARED_ALLY_RATE_ATTEMPT')
    compatible = [a for a in rate_apps if possible_intersection(target, a['target'])]
    if not compatible: return dict(match='NO', reason='DISJOINT_ENEMY_SELECTORS')
    if enemies is not None:
        if not MANDATORY_ROLES <= {e['role'] for e in enemies}:
            return dict(match='UNKNOWN', reason='INVALID_ENEMY_FORMATION_CONTEXT')
        hits = [e for e in enemies if matches(target, e)]
        if not hits: return dict(match='NO', reason='NO_ENEMY_MATCHES')
        if target['selection'] == 'ALL':
            overlap = any(a['target']['selection']=='ALL' and matches(a['target'], e) for e in hits for a in compatible)
        else:
            # Rank ties/order not simulated: every possible selected enemy must be covered.
            overlap = all(any(a['target']['selection']=='ALL' and matches(a['target'], e) for a in compatible) for e in hits)
        return dict(match='CONFIRMED' if overlap else 'CONDITIONAL',
                    reason='KNOWN_ENEMY_RATE_OVERLAP' if overlap else 'RANDOM_OR_RANKED_OVERLAP_NOT_PROVED')
    if not r['target_exists']:
        return dict(match='CONDITIONAL', reason='ENEMY_COMPOSITION_NOT_GUARANTEED')
    # Enemy debuff ALL: its intersection with any guaranteed ALL-CC predicate suffices.
    if target['selection'] == 'ALL':
        for a in compatible:
            if a['target']['selection'] != 'ALL' or unknown_predicate(a['target']): continue
            intersection = copy.deepcopy(target)
            for key, domain in (('roles', ROLES), ('genders', GENDERS), ('natures', NATURES)):
                intersection[key] = list(set(target.get(key) or domain) & set(a['target'].get(key) or domain))
            if guaranteed_enemy_exists(intersection):
                return dict(match='CONFIRMED', reason='STRUCTURAL_ENEMY_RATE_OVERLAP')
    elif any(a['target']['selection']=='ALL' and contains_predicate(a['target'], target) for a in compatible):
        return dict(match='CONFIRMED', reason='GUARANTEED_SELECTED_ENEMY_COVERED_BY_RATE')
    return dict(match='CONDITIONAL', reason='ENEMY_APPLICATION_OVERLAP_NOT_GUARANTEED')


def dealer_global():
    return dict(id='synthetic:dealer', role='SUPPORT', gender='MALE', nature='WATER',
                applications=[dict(mode='RATE_BASED', target=dict(selection='ALL', roles=[], genders=[], natures=[]))])


def synthetic(template, name, points=30., side='ALLY', **target_kw):
    row = copy.deepcopy(template)
    t = dict(side=side, selection='ALL', roles=[], genders=[], natures=[], quantity=None)
    t.update(target_kw)
    row.update(id='synthetic:'+name, name='SYNTH '+name, magnitude=points, targets=[t],
               route='TEST_ONLY', availability=1., eligible_fraction=1., conditional=False,
               magnitude_unit='CONFIRMED_NOMINAL_POINTS', evidence=[], documented_evidence=[])
    return annotate(row)


def compare(old, new):
    before = {r['witness']['id']: r for r in old['rows']}
    return [dict(id=r['witness']['id'], name=r['witness']['name'],
                 old_band=before.get(r['witness']['id'], {}).get('classification', {}).get('band'),
                 old_score=before.get(r['witness']['id'], {}).get('score'),
                 new_band=r['classification']['band'], new_score=r['score']) for r in new['rows']]


def run(data):
    rows = {s: extract(data, s) for s in ('BASE', 'MAX')}
    result = dict(policy=POLICY, integrated=False, approved=False, application_unchanged=f.POLICY,
                  formation_rule=FORMATION_RULE, nominal_points_rule=POINTS_RULE,
                  weights=WEIGHTS, coverage_weights=COVERAGE_WEIGHTS, reference_stage='MAX', stages={},
                  score_rank_policy='SOFT_SAME_1_PERCENT_PRIOR' if SOFT_SCORE_RANK else 'B_V6_HARD_MIDRANK')
    frozen = json.loads((ROOT/'target/cc-focal-v6-final-20261009/focal.json').read_text(encoding='utf-8'))
    for stage in ('BASE', 'MAX'):
        old = dict(rows=sum((v['rows'] for v in frozen['stages'][stage]['boost'].values()), []))
        current = evaluate(rows[stage], rows['MAX'])
        for r in current['rows']:
            r['minimum_with_global_dealer'] = minimum(r, dealer=dealer_global())
        result['stages'][stage] = dict(boost=current, changes=compare(old, current))
    base = result['stages']['MAX']['boost']
    template = rows['MAX'][0]
    result['experiments'] = {}
    additions = {
        'new_global35_40_50': [synthetic(template, str(p), p) for p in (35,40,50)],
        'many_global40_ties': [synthetic(template, f'tie40-{i}',40) for i in range(40)],
        'local5000': [synthetic(template, 'local5000',5000,side='ENEMY',selection='HIGHEST',quantity=1)],
        'conditional_fire5000': [synthetic(template,'fire5000',5000,side='ENEMY',natures=['FIRE'])],
        'global_debuff30': [synthetic(template,'debuff30',30,side='ENEMY')],
        'exact_global30': [synthetic(template,'exact30',30)],
        'near_global30': [synthetic(template,'near30',30.001)],
    }
    for name, added in additions.items():
        after = evaluate(rows['MAX']+added, rows['MAX']+added)
        result['experiments'][name] = dict(inputs=added, result=after, changes=compare(base,after))
    tiny = copy.deepcopy(rows['MAX'])
    next(r for r in tiny if r['name']=='6th Mizukage Chojuro')['magnitude'] += .001
    result['experiments']['one_magnitude_001'] = dict(result=evaluate(tiny,tiny), changes=compare(base,evaluate(tiny,tiny)))
    result['edge_cases'] = {}
    for label, n in (('three_tied',3),('thirty_tied',30),('low_dispersion',30)):
        pool = [synthetic(template,f'{label}-{i}',30+i*.00001 if label=='low_dispersion' else 30) for i in range(n)]
        result['edge_cases'][label] = evaluate(pool,pool)
    # A genuinely different unit stays unresolved; not a small cohort with inflated percentiles.
    unknown = synthetic(template,'relative_multiplier30',30)
    unknown['magnitude_unit'] = 'RELATIVE_MULTIPLIER_WITH_UNKNOWN_BASELINE'
    result['incomparable_units'] = evaluate(rows['MAX']+[unknown],rows['MAX']+[unknown])
    metadata = {}
    for p in (ROOT/'data/intake/package/content').glob('*.json'):
        entity=json.loads(p.read_text(encoding='utf-8'))
        if entity.get('kind')=='ninja_definition': metadata[entity['id']]=[entity.get('release_year'),entity.get('release_month')]
    recent={key for key,date in metadata.items() if (date[0] or 0)>=2023}
    selected=[r for r in rows['MAX'] if r['id'] in recent]
    result['period_checks']=dict(released_since=2023,
        FULL_CATALOGUE=evaluate(selected,rows['MAX']), SELECTED_PERIOD=evaluate(selected,selected))
    result['release_metadata_sha256']=hashlib.sha256(json.dumps(metadata,sort_keys=True).encode()).hexdigest()
    return result


def report(result):
    out=['# CC Boost — referencia común: resultados experimentales','',f"Política `{POLICY}`. No integrada.",'',
         'B v6 anterior separaba dos distribuciones; sus bandas y Scores de origen se muestran solo como comparación histórica, no como magnitudes intercambiables.',
         'La columna de mínimo prueba un aplicador hipotético Supporter/Male/Water con CC RATE_BASED global. No garantiza utilidad para cualquier aplicador ni éxito del CC.', '']
    for stage, v in result['stages'].items():
        out += [f'## {stage} contra referencia MAX común','',
                '| Ninja | Puntos | Mecanismo | B v6 → común | Score v6 → común | M normalizada | C normalizada | A | G objetivo | Amplitud de predicado | Extensión | Mínimo Minor con dealer global |',
                '|---|---:|---|---|---:|---:|---:|---:|---:|---:|---|---|']
        changes={r['id']:r for r in v['changes']}
        for row in v['boost']['rows']:
            w=row['witness']; old=changes[w['id']]
            out.append(f"| {w['name']} | {w['magnitude']:g} | {w['mechanism']} | {old['old_band']} → {old['new_band']} | {old['old_score']:.3f} → {row['score']:.3f} | {row['components']['magnitude']:.3f} | {row['components']['coverage']:.3f} | {int(w['temporal_initial'])} | {int(w['target_exists'])} | {w['predicate_breadth']:.3f} | {w['selection_extent']} | {row['minimum_with_global_dealer']['match']} ({row['minimum_with_global_dealer']['reason']}) |")
        out += ['',f"n de Score y magnitud: {v['boost']['reference_scores']['n']} / {v['boost']['reference_components']['magnitude']['n']}.",'']
    out += ['## Evolución temporal del pool','', '| Experimento | Cambios de banda anteriores | Sintéticos |', '|---|---:|---|']
    for name, v in result['experiments'].items():
        changed=[r for r in v['changes'] if r['old_band'] is not None and r['old_band']!=r['new_band']]
        new=[f"{r['name']}: {r['new_score']:.3f}/{r['new_band']}" for r in v['changes'] if r['old_band'] is None]
        if len(new) > 5:
            groups = {}
            for r in v['changes']:
                if r['old_band'] is None:
                    key = (r['new_band'], round(r['new_score'], 3))
                    groups[key] = groups.get(key, 0) + 1
            new = [f'{n} candidatos: {score:.3f}/{band}' for (band, score), n in groups.items()]
        out.append(f"| {name} | {len(changed)} | {'; '.join(new) or 'sin candidatos añadidos'} |")
    out += ['', 'Todos los cambios, referencias, selectores y contribuciones se conservan en unified-boost.json. No hay tiradas ni formaciones hipotéticas ponderadas.','']
    return '\n'.join(out).rstrip()+'\n'


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('output',type=Path)
    p.add_argument('--report',type=Path)
    p.add_argument('--hard-score-rank',action='store_true',help='Ablation: retain B v6 hard Score midrank')
    args=p.parse_args();out=args.output.resolve()
    if out.exists() or not out.is_relative_to(ROOT/'target'):raise SystemExit('Refusing overwrite or output outside target')
    if args.report and not args.report.resolve().is_relative_to(ROOT/'docs/reports'):raise SystemExit('Report must stay under docs/reports')
    global SOFT_SCORE_RANK
    SOFT_SCORE_RANK=not args.hard_score_rank
    raw=f.DIAGNOSTIC.read_bytes();result=run(json.loads(raw))
    result.update(source=str(f.DIAGNOSTIC.relative_to(ROOT)),source_sha256=hashlib.sha256(raw).hexdigest())
    out.mkdir(parents=True)
    (out/'unified-boost.json').write_text(json.dumps(result,indent=2,ensure_ascii=False,allow_nan=False)+'\n',encoding='utf-8')
    if args.report:args.report.write_text(report(result),encoding='utf-8')
    print(json.dumps(dict(policy=POLICY,candidates=len(result['stages']['MAX']['boost']['rows']),output=str(out))))


if __name__=='__main__':main()
