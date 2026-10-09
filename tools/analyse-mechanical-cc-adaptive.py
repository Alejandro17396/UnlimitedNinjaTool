"""Isolated, deterministic CC calibration experiment. No application/catalogue writes.

Input is the real mechanical_cc_review Rust diagnostic. Scores below are policy
hypotheses, not game probabilities, speed calculations or published impact bands.
"""
import argparse
import copy
import hashlib
import itertools
import json
import math
from pathlib import Path
import statistics

POLICY = "cc-adaptive-composite-experiment-v4-20261009"
NUMERIC_CONTRAST_PRIOR = .05
SCORE_CONTRAST_PRIOR = .01
SCENARIOS = {
    "A_priorities": dict(persistence=.30, rate=.28, attempts=.14, coverage=.12,
                         initiative=.10, duration=.03, complement=.03),
    "B_breadth": dict(persistence=.28, rate=.24, attempts=.18, coverage=.15,
                     initiative=.10, duration=.02, complement=.03),
    "C_opening": dict(persistence=.28, rate=.26, attempts=.13, coverage=.12,
                      initiative=.15, duration=.03, complement=.03),
}
BOOST_SCENARIOS = {
    "A_priorities": dict(magnitude=.75, coverage=.18, availability=.07),
    "B_breadth": dict(magnitude=.65, coverage=.25, availability=.10),
    "C_opening": dict(magnitude=.80, coverage=.12, availability=.08),
}
THRESHOLDS = (.35, .60, .80, .93)
BANDS = ("Minor", "Moderate", "High", "Very High", "Exceptional")
EPS = 1e-9


def quantile(values, p):
    v = sorted(values)
    if not v:
        return None
    h = (len(v) - 1) * p
    lo = math.floor(h)
    return v[lo] + (h-lo) * (v[min(lo+1, len(v)-1)]-v[lo])


def midrank(x, values):
    if not values:
        return .5
    return (sum(v < x-EPS for v in values) + .5*sum(abs(v-x) <= EPS for v in values))/len(values)


def norm(x, values, categorical=False):
    """70% confidence-shrunk midrank + 30% bounded ratio to median.

    Ordinal categories use rank only. Constant populations are neutral, not
    exceptional. There is no numerical cross-stat addition before normalization.
    """
    if x is None or not values or max(values)-min(values) <= EPS:
        return .5
    r = (len(values)*midrank(x, values)+3*.5)/(len(values)+3)
    if categorical:
        return r
    m = quantile(values, .5)
    # A zero median has no meaningful positive ratio; retain bounded rank only.
    if m <= EPS:
        return r
    spread = quantile(values,.75)-quantile(values,.25)
    contrast = spread/(spread+NUMERIC_CONTRAST_PRIOR*abs(m))
    r = .5+contrast*(r-.5)
    return .7*r + .3*x/(x+m)


def stats(values):
    v = sorted(values)
    q1, med, q3 = [quantile(v, p) for p in (.25, .5, .75)]
    return dict(n=len(v), values=v, q1=q1, median=med, q3=q3,
                iqr=None if not v else q3-q1,
                fence=None if not v else q3+1.5*(q3-q1))


def stability_rank(score,population):
    if max(population)-min(population)<=EPS:
        return 1.  # no remaining contrast: the block did not leave this candidate behind
    return (len(population)*midrank(score,population)+1.5)/(len(population)+3)


def classified(score, population, stable=True, stable_high=True):
    p = stats(population)
    q = (len(population)*midrank(score, population)+1.5)/(len(population)+3)
    contrast = ((p['iqr'] or 0)/((p['iqr'] or 0)+SCORE_CONTRAST_PRIOR*abs(p['median'] or 0))
                if p['iqr'] or p['median'] else 0)
    q = .5+contrast*(q-.5)
    if len(population) <= 3:
        return dict(band="Unbanded", percentile=q, robust=False, confidence="SMALL_POOL")
    if p['iqr'] is None or max(population)-min(population) <= EPS:
        return dict(band="Moderate", percentile=.5, robust=False, confidence="ALL_TIED")
    rank = sum(q >= t-EPS for t in THRESHOLDS)
    robust = p['iqr'] > EPS and score > p['fence']+EPS
    if rank == 4 and (not robust or not stable):
        rank = 3
    if rank>=3 and not stable_high:
        rank=2
    return dict(band=BANDS[rank], percentile=q, robust=robust, contrast=contrast,
                confidence="EXPERIMENTAL", exceptional_stable=stable, upper_band_stable=stable_high)


def restrictions(t):
    return {k: t[k] for k in ('roles', 'genders', 'natures', 'combat_types',
                              'character_ids', 'character_group_ids') if t.get(k)}


def scope(t):
    # Ordinal labels, not invented fractions of a hypothetical enemy formation.
    if t['selection'] == 'ALL':
        return 1 if restrictions(t) else 2  # qualified set / whole team
    return 1 if (t.get('quantity') or 1) > 1 else 0  # multi / one


def branch_mass(a):
    c = a['attempt'].get('choice')
    if not c:
        return 1.
    g = a['choice_group']
    assert g['relation'] == 'INDEPENDENT' and g['scope'] == 'PER_ACTIVATION'
    alternatives = g['alternatives']
    assert abs(sum(x['weight'] for x in alternatives)-100) < EPS
    return next(x['weight']/100 for x in alternatives if x['id'] == c['alternative_id'])


def proc_mass(a):
    av = a['atom']['availability']
    if 'chance' not in av:
        return 1.
    assert av['chance_scope'] == 'PER_ACTIVATION'
    return av['chance']/100


def compatible_enemy(a, enemy):
    return all(not a['target'].get(k) or v in a['target'][k]
               for k, v in enemy.items())


def whole_selector_union(apps):
    """Coverage of attempted states, not success. Prove over finite declared categories.

    A guaranteed OR slot must cover a class in every alternative. Random/HP,
    unknown identity/group predicates and proc-only clauses cannot prove a union.
    """
    groups={}
    for a in apps:
        key=(a['attempt'].get('choice') or {}).get('group_id',a['atom']['provenance']['effect_id'])
        groups.setdefault(key,[]).append(a)
    classes=itertools.product(['SUPPORT','ASSAULTER','VANGUARD'],['MALE','FEMALE',None],
                              ['NONE','FIRE','WATER','WIND','EARTH','THUNDER'])
    for role,gender,nature in classes:
        e=dict(roles=role,genders=gender,natures=nature)
        if not any(all(a['target']['selection']=='ALL' and proc_mass(a)>=1-EPS
                       and not any(a['target'].get(k) for k in ('combat_types','character_ids','character_group_ids'))
                       and compatible_enemy(a,e) for a in group) for group in groups.values()):
            return False
    return bool(groups)


def opening(ctx):
    ag, speed = 0., 0.
    seen = set()
    for c in ctx['application']['opening_modifiers']:
        a = c['atom']; s = a['signal']; p = a['provenance']
        key = (p['effect_id'], p['action_index'])
        if key in seen or not c['opening'] or c['compatibility'] != 'APPLICABLE':
            continue
        if s.get('operation') != 'ADD_PERCENT_POINTS':
            continue
        seen.add(key)
        if s['stat_id'] == 'stat:agility': ag += a.get('value', 0)
        if s['stat_id'] == 'stat:speed': speed += a.get('value', 0)
    return ag, speed


def make_witness(entity, stage, ctx, key, apps, enemy):
    for group_id in {(a['attempt'].get('choice') or {}).get('group_id') for a in apps} - {None}:
        modes={a['attempt']['application']['type'] for a in apps
               if (a['attempt'].get('choice') or {}).get('group_id')==group_id}
        if len(modes)>1:
            raise ValueError('Mixed RATE/DIRECT OR is outside the audited experiment; do not invent a conversion')
    selected = [a for a in apps if compatible_enemy(a, enemy)]
    if not selected:
        return None
    rate_apps = [a for a in selected if a['attempt']['application']['type'] == 'RATE_BASED']
    direct = [a for a in selected if a['attempt']['application']['type'] == 'DIRECT']
    assert len(rate_apps)+len(direct) == len(selected), 'Unknown CC mode cannot be imputed'
    primary = rate_apps or direct
    weights = [branch_mass(a)*proc_mass(a) for a in primary]
    n = sum(weights)
    if n <= EPS:
        return None
    def mean(f):
        values = [f(a) for a in primary]
        return None if any(v is None for v in values) else sum(w*v for w,v in zip(weights,values))/n
    rates = {(r['effect_id'], r['action_index']): r['nominal_points'] for r in ctx['own_rates']}
    rate = mean(lambda a: rates[(a['atom']['provenance']['effect_id'],
                                a['atom']['provenance']['action_index'])]) if rate_apps else None
    sc = [sum(w for a,w in zip(primary,weights) if scope(a['target']) == k)/n for k in range(3)]
    ag, speed = opening(ctx)
    extra_n = sum(branch_mass(a)*proc_mass(a) for a in direct) if rate_apps else None
    extra_p = (sum(branch_mass(a)*proc_mass(a)*(a['removal_policy']=='UNCLEANSABLE')
                   for a in direct)/extra_n) if extra_n else 0.
    extra_sc = ([sum(branch_mass(a)*proc_mass(a) for a in direct if scope(a['target']) == k)/extra_n
                 for k in range(3)] if extra_n else [0.,0.,0.])
    return dict(id=entity['id'], name=entity['name'], stage=stage, source_nature=ctx['source_nature'],
                ability=key[0], variant=key[1], enemy=enemy, role=ctx['application']['role'],
                mode='RATE_BASED' if rate_apps else 'DIRECT',
                persistence=mean(lambda a: float(a['removal_policy']=='UNCLEANSABLE')),
                rate=rate, attempts=n, coverage=max(scope(a['target']) for a in primary),
                selector_union_global=False,
                all_target_mass=sum(w for a,w in zip(primary,weights) if a['target']['selection']=='ALL'),
                scope_shares=sc, duration=mean(lambda a: a['duration_rounds']),
                growth=(ctx['application'].get('agility') or {}).get('growth'),
                sheet_agility=(ctx['application'].get('agility') or {}).get('value'),
                agility_bonus=ag, speed_bonus=speed,
                direct_extra=extra_n, extra_persistence=extra_p, extra_scope_shares=extra_sc,
                applications=[dict(status=a['status_name'], mode=a['attempt']['application']['type'],
                                   weight=branch_mass(a), proc=proc_mass(a), target=a['target'],
                                   effect=a['atom']['provenance']['effect_id'],
                                   uncertainty=a['attempt'].get('target_context')) for a in selected],
                conditional=any(restrictions(a['target']) for a in primary))


def global_floor_witness(entity, stage, ctx, key, apps):
    mode='RATE_BASED' if any(a['attempt']['application']['type']=='RATE_BASED' for a in apps) else 'DIRECT'
    if not whole_selector_union([a for a in apps if a['attempt']['application']['type']==mode]):
        return None
    rows=[make_witness(entity,stage,ctx,key,apps,dict(roles=r,genders=g,natures=n))
          for r,g,n in itertools.product(['SUPPORT','ASSAULTER','VANGUARD'],['MALE','FEMALE',None],
                                        ['NONE','FIRE','WATER','WIND','EARTH','THUNDER'])]
    assert all(r is not None and r['mode']==mode for r in rows)
    w=copy.deepcopy(rows[0])
    # Preserve a floor across declared target classes. Never graft the highest
    # male-only rate onto the female coverage of a different clause.
    for k in ('persistence','rate','attempts','duration','direct_extra','extra_persistence'):
        w[k]=None if any(r[k] is None for r in rows) else min(r[k] for r in rows)
    global_share=min(r['all_target_mass'] for r in rows)/w['attempts']
    # A global attempt plus a random attempt is not two global attempts.
    limited_share=min(r['scope_shares'][0] for r in rows)
    shares=[min(limited_share,1-global_share),max(0.,1-global_share-limited_share),global_share]
    w.update(enemy={},coverage=2,scope_shares=shares,selector_union_global=True,
             conditional=False,aggregation='GLOBAL_SELECTOR_FLOOR')
    w['applications']=list({a['effect']:a for r in rows for a in r['applications']}.values())
    return w


def portfolios(apps):
    slots={}
    for a in apps:
        key=(a['attempt'].get('choice') or {}).get('group_id',a['atom']['provenance']['effect_id'])
        slots.setdefault(key,[]).append(a)
    rate_slots=[v for v in slots.values() if any(a['attempt']['application']['type']=='RATE_BASED' for a in v)]
    if not rate_slots:
        return [apps]  # exclusively DIRECT retains all compatible independent attempts
    # Score a capacity frontier, not a simulated choice to turn off actual effects.
    # Whole OR slots stay intact. Extra lower-quality independent attempts can
    # never dilute the confirmed stronger sub-capacity of the same skill.
    return [[a for i,slot in enumerate(rate_slots) if mask & (1<<i) for a in slot]
            for mask in range(1,1<<len(rate_slots))]


def skill_records(apps):
    return [dict(status=a['status_name'],mode=a['attempt']['application']['type'],
                 choice=a['attempt'].get('choice'),target=a['target'],
                 availability=a['atom']['availability'],attempt=a['attempt'],
                 removal_policy=a['removal_policy'],duration_rounds=a['duration_rounds'],
                 provenance=a['atom']['provenance']) for a in apps]


def attach_complements(w,ctx,all_apps,chosen):
    ids={a['atom']['provenance']['effect_id'] for a in chosen}
    extras=[a for a in all_apps if a['atom']['provenance']['effect_id'] not in ids and compatible_enemy(a,w['enemy'])]
    if w.get('aggregation')=='GLOBAL_SELECTOR_FLOOR':
        # Qualified extras are not universal. Keep them in full evidence only.
        extras=[a for a in extras if not restrictions(a['target'])]
    mass=[branch_mass(a)*proc_mass(a) for a in extras]
    d=sum(mass)
    w['direct_extra']=sum(q for a,q in zip(extras,mass) if a['attempt']['application']['type']=='DIRECT')
    w['complement_mass']=d
    w['extra_persistence']=sum(q*(a['removal_policy']=='UNCLEANSABLE') for a,q in zip(extras,mass))/d if d else 0.
    w['extra_scope_shares']=[sum(q for a,q in zip(extras,mass) if scope(a['target'])==k)/d if d else 0. for k in range(3)]
    w['portfolio_effects']=sorted(ids)
    w['complements']=[dict(status=a['status_name'],mode=a['attempt']['application']['type'],mass=q,target=a['target']) for a,q in zip(extras,mass)]
    # Retain complete original applications, including conditions, source properties and provenance.
    w['skill_applications']=skill_records(all_apps)
    return w


def app_witnesses(data, stage):
    result = []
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
                dimensions = dict(roles=['SUPPORT','ASSAULTER','VANGUARD'],
                                  genders=['MALE','FEMALE'],
                                  natures=['NONE','FIRE','WATER','WIND','EARTH','THUNDER'])
                dimensions = {k: v for k,v in dimensions.items() if any(a['target'].get(k) for a in apps)}
                enemies = [dict(zip(dimensions, values)) for values in itertools.product(*dimensions.values())]
                for chosen in portfolios(apps):
                    floor=global_floor_witness(c['entity'],stage,ctx,key,chosen)
                    if floor:
                        floor['skill_applications']=skill_records(apps)
                        result.append(attach_complements(floor,ctx,apps,chosen) if floor['mode']=='RATE_BASED' else floor)
                    seen = set()
                    for enemy in enemies:
                        w = make_witness(c['entity'], stage, ctx, key, chosen, enemy)
                        if w is None:
                            continue
                        w['skill_applications']=skill_records(apps)
                        signature = tuple(a['effect'] for a in w['applications'])
                        if signature not in seen:
                            result.append(attach_complements(w,ctx,apps,chosen) if w['mode']=='RATE_BASED' else w); seen.add(signature)
    return result


def references(witnesses):
    # One upper-envelope observation per source/component, never per Nature or OR branch.
    # Envelopes define references only. Every scored vector is a real coherent witness.
    result = {}
    for field in ('rate','attempts','coverage','duration','growth','agility_bonus','speed_bonus','direct_extra','complement_mass'):
        caps = {}
        for w in witnesses:
            x = w.get(field)
            if x is not None:
                caps[w['id']] = max(x,caps.get(w['id'],x))
        result[field] = list(caps.values())
    result['role_growth'] = {}
    for role in {w['role'] for w in witnesses}:
        caps = {w['id']:w['growth'] for w in witnesses if w['role']==role and w['growth'] is not None}
        result['role_growth'][role] = list(caps.values())
    return result


def components(w, refs):
    cg = refs['role_growth'].get(w['role'],[])
    growth = .5 if len(cg)<=3 else norm(w['growth'],cg)
    initiative_parts = dict(growth=growth, supporter=float(w['role']=='SUPPORT'),
                            speed=norm(w['speed_bonus'],refs['speed_bonus']),
                            agility=norm(w['agility_bonus'],refs['agility_bonus']))
    # One opening budget. Sheet agility is shown but excluded (strongly correlated with growth).
    init = .4*growth + .2*initiative_parts['supporter'] + .3*initiative_parts['speed'] + .1*initiative_parts['agility']
    cov = sum(v*norm(k,refs['coverage'],True) for k,v in enumerate(w['scope_shares']))
    extra = None
    if w['direct_extra'] is not None:
        positive = [v for v in refs['complement_mass'] if v>0]
        m = quantile(positive,.5) or 1.
        x = w.get('complement_mass',w['direct_extra'])
        quality = (.7*w['extra_persistence'] + .3*sum(v*norm(k,refs['coverage'],True)
                                                       for k,v in enumerate(w['extra_scope_shares'])))
        extra = x/(x+m)*quality
    return dict(persistence=w['persistence'], rate=norm(w['rate'],refs['rate']) if w['rate'] is not None else None,
                attempts=norm(w['attempts'],refs['attempts']), coverage=cov,
                initiative=init, duration=norm(w['duration'],refs['duration']), complement=extra), initiative_parts


def weighted(comp, weights, refs=None):
    active = {k:v for k,v in weights.items() if comp.get(k) is not None and v>0}
    # An invariant duration has no comparative information. No free points for universal two rounds.
    if refs and len(set(refs['duration']))<=1:
        active.pop('duration',None)
    den = sum(active.values())
    effective = {k:v/den for k,v in active.items()}
    breakdown = {k:100*effective[k]*comp[k] for k in effective}
    return sum(breakdown.values()), effective, breakdown


def evaluate_apps(witnesses, ref_witnesses, weights, jackknife=True):
    refs = references(ref_witnesses)
    def select(rows, ww):
        chosen = {}
        for w in rows:
            comp, init = components(w,refs)
            score,eff,parts = weighted(comp,ww,refs)
            row = dict(witness=w, components=comp, initiative_parts=init,
                       score=score, effective_weights=eff, contributions=parts)
            # Stable ties select one real witness; never combine its maxima with another.
            if w['id'] not in chosen or score > chosen[w['id']]['score']+EPS:
                chosen[w['id']] = row
        return chosen
    selected = select(witnesses,weights); benchmark = select(ref_witnesses,weights)
    population = [r['score'] for r in benchmark.values()]
    for row in selected.values():
        row['classification'] = classified(row['score'],population)
    if jackknife:
        # Statistical stability guard for Exceptional: removing any one major block
        # must still leave the candidate in the top 20%, using coherent reselected witnesses.
        ranks = {k:[] for k in selected}
        for block in ('persistence','rate','attempts','coverage','initiative'):
            alternative = dict(weights);alternative[block]=0.
            other = select(witnesses,alternative); pool = select(ref_witnesses,alternative)
            scores = [r['score'] for r in pool.values()]
            for key in ranks:
                ranks[key].append(stability_rank(other[key]['score'],scores))
        for key,row in selected.items():
            row['leave_one_block_out_min_percentile'] = min(ranks[key])
            row['classification'] = classified(row['score'],population,min(ranks[key])>=.80-EPS,min(ranks[key])>=.60-EPS)
    return dict(rows=sorted(selected.values(),key=lambda r:(-r['score'],r['witness']['name'])),
                reference_components={k:stats(v) for k,v in refs.items() if k!='role_growth'},
                reference_scores=stats(population))


def boosts(data, stage):
    # mechanical_cc_review emits query responses in declared BASE, MAX order;
    # scope is the reference scope, not a copy of the request's stage.
    assert len(data['boost_queries']) == 2
    q = data['boost_queries'][('BASE','MAX').index(stage)]
    coverage = {x['entity']['id']:x for x in data['boost_coverage'] if x['stage']==stage}
    rate_ids = {c['entity']['id'] for c in data['candidates'] if c['stage']==stage
                and any(ctx['own_rates'] for ctx in c['contexts'])}
    rows = []
    for card in q['cards']:
        ctx = next(w['cc'] for w in card['witnesses'] if w.get('cc') and w['cc']['boost_present'])
        compatible = [c for c in ctx['boost']['contributions'] if c['compatibility'] in ('APPLICABLE','POTENTIAL','CONDITIONAL')]
        direct_doc = ctx['documented_boosts']
        ready = ctx['boost_points'] or 0.
        # Restricted potential is never added to a general ready benefit. No stacking inference.
        local = max([abs(c['atom'].get('value',0)) for c in compatible] + [e['points'] for e in direct_doc]+[0])
        magnitude = ready if ready>0 else local
        if magnitude<=0:
            continue
        targets = ([c['atom']['recipients']['selector'] for c in compatible]+[e['target'] for e in direct_doc])
        enemy_targets = [t for t in targets if t['side']=='ENEMY']
        escope = min((scope(t) for t in enemy_targets),default=2)
        prior = ready>0 or bool(direct_doc) or any(c['opening'] for c in compatible)
        eligible = len(coverage[card['entity']['id']]['eligible_recipients'])
        denominator = len(rate_ids)-int(card['entity']['id'] in rate_ids)
        rows.append(dict(id=card['entity']['id'],name=card['entity']['name'],stage=stage,
                         resolved_stage=card['stage'],magnitude=magnitude,ready_points=ready,
                         availability=float(prior),enemy_scope=escope,eligible=eligible,
                         eligible_fraction=eligible/denominator,denominator=denominator,
                         conditional=ready<=0,targets=targets,
                         recipient_builds=coverage[card['entity']['id']]['eligible_recipients']))
    return rows


def evaluate_boost(rows, benchmark, weights):
    refs={k:[r[k] for r in benchmark] for k in ('magnitude','enemy_scope','eligible_fraction')}
    def score(r):
        comp=dict(magnitude=norm(r['magnitude'],refs['magnitude']),
                  coverage=.5*norm(r['enemy_scope'],refs['enemy_scope'],True)
                           +.5*norm(r['eligible_fraction'],refs['eligible_fraction']),
                  availability=r['availability'])
        s,eff,parts=weighted(comp,weights)
        return dict(witness=r,score=s,components=comp,contributions=parts,effective_weights=eff)
    population=[score(r)['score'] for r in benchmark]
    result=[score(r) for r in rows]
    for r in result:
        ranks=[]
        for block in weights:
            alternative=dict(weights);alternative[block]=0.
            values=[weighted(score(b)['components'],alternative)[0] for b in benchmark]
            v=weighted(r['components'],alternative)[0]
            ranks.append(stability_rank(v,values))
        r['leave_one_block_out_min_percentile']=min(ranks)
        r['classification']=classified(r['score'],population,min(ranks)>=.80-EPS,min(ranks)>=.60-EPS)
        r['ready_pair_supported']=not r['witness']['conditional']
    return dict(rows=sorted(result,key=lambda r:(-r['score'],r['witness']['name'])),
                reference_components={k:stats(v) for k,v in refs.items()},reference_scores=stats(population))


def synthetic_app(template, name, n=3, rate=110, direct=False, persistence=1., scope_level=2):
    w=copy.deepcopy(template)
    w.update(id='synthetic:'+name,name='SYNTH '+name,ability='synthetic:'+name,variant='TEST_ONLY',
             source_nature='WATER',enemy={},mode='DIRECT' if direct else 'RATE_BASED',
             persistence=persistence,attempts=float(n),rate=None if direct else float(rate),
             coverage=scope_level,scope_shares=[float(k==scope_level) for k in range(3)],
             direct_extra=None if direct else 0.,extra_persistence=0.,extra_scope_shares=[0.,0.,0.],
             complement_mass=None if direct else 0.,
             applications=[],conditional=scope_level<2)
    return w


def experiments(app_rows, boost_rows):
    weights=SCENARIOS['A_priorities'];bw=BOOST_SCENARIOS['A_priorities']
    base=evaluate_apps(app_rows,app_rows,weights)
    bbase=evaluate_boost(boost_rows,boost_rows,bw)
    template=next((w for w in app_rows if w['name']=='Shikamaru Nara'),app_rows[0])
    app_tests={
        'three_four_global_110_120':[synthetic_app(template,'global3-110',3,110),synthetic_app(template,'global4-120',4,120)],
        'new_rate_cohort':[synthetic_app(template,f'rate-{r}-{i}',2,r) for i,r in enumerate([110,110,120,120,130,150])],
        'direct_global':[synthetic_app(template,'direct-global2',2,direct=True),synthetic_app(template,'direct-global3',3,direct=True)],
        'isolated_rate_extreme':[synthetic_app(template,'rate10000-limited-cleanable',1,10000,persistence=0.,scope_level=0)],
        'isolated_attempt_extreme':[synthetic_app(template,'100-attempts-cleanable',100,90,persistence=0.,scope_level=0)],
    }
    low = synthetic_app(template,'direct-global1-slow',1,direct=True)
    low.update(role='ASSAULTER',growth=30.,speed_bonus=0.,agility_bonus=0.)
    app_tests['direct_global'].append(low)
    result=[]
    def changes(old,new):
        prior={r['witness']['id']:r for r in old['rows']}
        records=[]
        for r in new['rows']:
            key=r['witness']['id'];p=prior.get(key)
            records.append(dict(id=key,name=r['witness']['name'],old_score=p['score'] if p else None,
                                new_score=r['score'],delta=r['score']-p['score'] if p else None,
                                old_band=p['classification']['band'] if p else None,
                                new_band=r['classification']['band']))
        return records
    for name,added in app_tests.items():
        pool=app_rows+added;after=evaluate_apps(pool,pool,weights)
        result.append(dict(name=name,profile='APPLICATION',added=[w['id'] for w in added],
                           added_inputs=added,after_rows=after['rows'],
                           before=base['reference_scores'],after=after['reference_scores'],
                           components_after=after['reference_components'],changes=changes(base,after)))
    bt=copy.deepcopy(boost_rows[0]);bt.update(enemy_scope=2,eligible_fraction=1.,availability=1.,conditional=False)
    for name,values in [('boost35_40_50',[35,40,50]),('many_boost40_ties',[40]*40),('isolated_local5000',[5000])]:
        added=[]
        for i,value in enumerate(values):
            x=copy.deepcopy(bt);x.update(id=f'synthetic:{name}:{i}',name=f'SYNTH {name}:{i}',magnitude=value,ready_points=value)
            if name=='isolated_local5000':x.update(enemy_scope=0,eligible_fraction=1.,conditional=True,ready_points=0.)
            added.append(x)
        pool=boost_rows+added;after=evaluate_boost(pool,pool,bw)
        result.append(dict(name=name,profile='BOOST',added=[w['id'] for w in added],
                           added_inputs=added,after_rows=after['rows'],
                           before=bbase['reference_scores'],after=after['reference_scores'],
                           components_after=after['reference_components'],changes=changes(bbase,after)))
    # Flat/small populations are tested separately, not added to the real catalogue.
    edge=[]
    for name,n in [('all_tied_30',30),('small_three',3),('small_eight',8),('low_dispersion',30)]:
        pop=[synthetic_app(template,f'{name}-{i}',2,90+i*.0001 if name=='low_dispersion' else 90) for i in range(n)]
        e=evaluate_apps(pop,pop,weights)
        edge.append(dict(name=name,reference=e['reference_scores'],bands=[r['classification']['band'] for r in e['rows']],
                         score_range=[min(r['score'] for r in e['rows']),max(r['score'] for r in e['rows'])]))
    return result,edge


def sensitivity(apps,boost_rows):
    global NUMERIC_CONTRAST_PRIOR,SCORE_CONTRAST_PRIOR,THRESHOLDS
    before=(NUMERIC_CONTRAST_PRIOR,SCORE_CONTRAST_PRIOR,THRESHOLDS)
    base=evaluate_apps(apps,apps,SCENARIOS['B_breadth'])
    bb=evaluate_boost(boost_rows,boost_rows,BOOST_SCENARIOS['B_breadth'])
    def compare(old,new):
        prior={r['witness']['id']:r for r in old['rows']}
        return [dict(name=r['witness']['name'],score=r['score'],band=r['classification']['band'],
                     old_band=prior[r['witness']['id']]['classification']['band']) for r in new['rows']
                if r['classification']['band']!=prior[r['witness']['id']]['classification']['band']]
    results=[]
    try:
        for tau,epsilon in itertools.product([.025,.05,.10],[.005,.01,.02]):
            NUMERIC_CONTRAST_PRIOR=tau;SCORE_CONTRAST_PRIOR=epsilon
            a=evaluate_apps(apps,apps,SCENARIOS['B_breadth'])
            b=evaluate_boost(boost_rows,boost_rows,BOOST_SCENARIOS['B_breadth'])
            results.append(dict(numeric_contrast=tau,score_contrast=epsilon,
                                application_changes=compare(base,a),boost_changes=compare(bb,b)))
        NUMERIC_CONTRAST_PRIOR,SCORE_CONTRAST_PRIOR=before[:2]
        for bounds in [(.20,.60,.80,.93),(.35,.60,.80,.93),(.35,.65,.85,.95)]:
            THRESHOLDS=bounds
            a=evaluate_apps(apps,apps,SCENARIOS['B_breadth']);b=evaluate_boost(boost_rows,boost_rows,BOOST_SCENARIOS['B_breadth'])
            results.append(dict(band_percentiles=bounds,application_changes=compare(base,a),boost_changes=compare(bb,b)))
    finally:
        NUMERIC_CONTRAST_PRIOR,SCORE_CONTRAST_PRIOR,THRESHOLDS=before
    return results


def render_inventory(result,path):
    lines=['# CC adaptativo — inventario experimental completo','',
           f"Política `{POLICY}`; simulación aislada, **no bandas de la aplicación**.",'',
           f"Diagnóstico real: `{result['source']}`; SHA-256 `{result['source_sha256']}`.",
           f"Referencia {result['reference_stage']} · {result['benchmark']} · percentiles de bandas {result['band_percentiles']}.",'',
           'Una fila por ninja y escenario. Las columnas normalizadas están en [0,1]. Score es la suma ponderada ×100; no probabilidad ni estadísticas finales.',
           'BASE y MAX usan la referencia MAX elegida. Los testigos completos y las contribuciones ponderadas están en el JSON reproducible. DIRECT omite tasa y redistribuye su presupuesto entre características presentes.',
           'Intentos principales describe el foco evaluado dentro de una misma habilidad, conservando cada grupo OR completo. Complemento X registra los intentos independientes restantes; el JSON conserva todas las aplicaciones reales en skill_applications. No implica que la habilidad deje de intentar sus otros efectos.',
           'Una banda de Boost condicional describe capacidad potencial; no certifica un aporte activo ni un mínimo garantizado para cualquier aplicador.', '']
    for stage in ('BASE','MAX'):
        for scenario in SCENARIOS:
            app=result['stages'][stage][scenario]['application'];boost=result['stages'][stage][scenario]['boost']
            lines += [f'## {stage} · {scenario} · Aplicación','',
                      '| Ninja | Score | Banda experimental | P | R | N | C | I | D | Complemento X | Intentos principales | Tasa media nominal principal | Variante / Nature | Puntos P/R/N/C/I/D/X |',
                      '|---|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|---|']
            def fmt(x):return '—' if x is None else f'{x:.3f}'
            for r in app['rows']:
                w=r['witness'];c=r['components']
                points='/'.join('—' if k not in r['contributions'] else f"{r['contributions'][k]:.2f}" for k in ('persistence','rate','attempts','coverage','initiative','duration','complement'))
                lines.append('| '+ ' | '.join([w['name'],f"{r['score']:.2f}",r['classification']['band']]+[fmt(c.get(k)) for k in ('persistence','rate','attempts','coverage','initiative','duration','complement')]+[fmt(w['attempts']),fmt(w['rate']),f"{w['variant']} / {w['source_nature']}",points])+ ' |')
            lines += ['',f'### {stage} · {scenario} · Potenciación','',
                      '| Ninja | Score | Banda experimental | Magnitud normalizada | Cobertura normalizada | Disponibilidad | Puntos locales / compatibles | Condicional | Receptores elegibles | Puntos M/C/A |',
                      '|---|---:|---|---:|---:|---:|---:|---|---:|---|']
            for r in boost['rows']:
                w=r['witness'];c=r['components']
                points='/'.join(f"{r['contributions'][k]:.2f}" for k in ('magnitude','coverage','availability'))
                lines.append(f"| {w['name']} | {r['score']:.2f} | {r['classification']['band']} | {c['magnitude']:.3f} | {c['coverage']:.3f} | {c['availability']:.3f} | {w['magnitude']:g} | {'Sí; no certifica mínimo incondicional' if w['conditional'] else 'No'} | {w['eligible']}/{w['denominator']} | {points} |")
            lines += ['']
    lines += ['## Experimentos de evolución','', 'Cambios de todos los candidatos y referencias: JSON. Se muestran cambios de banda existentes y todos los sintéticos.','']
    for e in result['experiments']:
        lines += [f"### {e['profile']} · {e['name']}",'',
                  f"Mediana Score: {e['before']['median']:.3f} → {e['after']['median']:.3f}; Q3: {e['before']['q3']:.3f} → {e['after']['q3']:.3f}.",'',
                  '| Ninja | Score anterior | Score nuevo | Δ | Banda anterior → nueva |','|---|---:|---:|---:|---|']
        for r in e['changes']:
            if r['old_band'] != r['new_band'] or r['old_band'] is None:
                old='—' if r['old_score'] is None else f"{r['old_score']:.2f}"
                delta='—' if r['delta'] is None else f"{r['delta']:+.2f}"
                lines.append(f"| {r['name']} | {old} | {r['new_score']:.2f} | {delta} | {r['old_band'] or 'nuevo'} → {r['new_band']} |")
        lines += ['']
    lines += ['## Cohortes planas/pequeñas','', '| Caso | Intervalo Score | Distribución de bandas |','|---|---|---|']
    from collections import Counter
    for e in result['edge_cases']:
        lines.append(f"| {e['name']} | {e['score_range'][0]:.3f}–{e['score_range'][1]:.3f} | {dict(Counter(e['bands']))} |")
    lines += ['','## Sensibilidad de parámetros (B)','',
              '| Prior contraste numérico | Prior contraste Score | Fronteras alternativas | Bandas App cambiadas | Bandas Boost cambiadas |',
              '|---|---|---|---:|---:|']
    for e in result['parameter_sensitivity']:
        lines.append(f"| {e.get('numeric_contrast','base')} | {e.get('score_contrast','base')} | {e.get('band_percentiles','base')} | {len(e['application_changes'])} | {len(e['boost_changes'])} |")
    path.write_text('\n'.join(lines)+'\n',encoding='utf-8')


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('diagnostic',type=Path)
    parser.add_argument('output',type=Path,help='New directory under workspace target')
    parser.add_argument('--inventory',type=Path)
    parser.add_argument('--released-since',type=int)
    parser.add_argument('--benchmark',choices=['FULL_CATALOGUE','SELECTED_PERIOD'],default='FULL_CATALOGUE')
    args=parser.parse_args();root=Path(__file__).resolve().parents[1]
    out=args.output.resolve()
    if out.exists() or not out.is_relative_to(root/'target'):
        raise SystemExit('Refusing overwrite or output outside workspace target')
    if args.inventory and not args.inventory.resolve().is_relative_to(root/'docs/reports'):
        raise SystemExit('Inventory must stay under docs/reports')
    raw=args.diagnostic.read_bytes();data=json.loads(raw)
    package={}
    for p in (root/'data/intake/package/content').glob('*.json'):
        c=json.loads(p.read_text(encoding='utf-8'))
        if c.get('kind')=='ninja_definition':package[c['id']]=c
    def eligible(id):
        return args.released_since is None or (package.get(id,{}).get('release_year') or 0)>=args.released_since
    apps={s:app_witnesses(data,s) for s in ('BASE','MAX')}
    bs={s:boosts(data,s) for s in ('BASE','MAX')}
    reference_apps=[w for w in apps['MAX'] if args.benchmark=='FULL_CATALOGUE' or eligible(w['id'])]
    reference_boost=[w for w in bs['MAX'] if args.benchmark=='FULL_CATALOGUE' or eligible(w['id'])]
    if not reference_apps or not reference_boost:
        raise SystemExit('Empty reference cohort; no bands can be calibrated')
    result=dict(policy=POLICY,source=str(args.diagnostic),source_sha256=hashlib.sha256(raw).hexdigest(),
                release_metadata_sha256=hashlib.sha256(json.dumps({k:[v.get('release_year'),v.get('release_month')] for k,v in package.items()},sort_keys=True).encode()).hexdigest(),
                integrated=False,approved=False,reference_stage='MAX',benchmark=args.benchmark,
                numeric_contrast_prior=NUMERIC_CONTRAST_PRIOR,score_contrast_prior=SCORE_CONTRAST_PRIOR,
                released_since=args.released_since,weights=SCENARIOS,boost_weights=BOOST_SCENARIOS,
                band_percentiles=THRESHOLDS,stages={})
    for stage in ('BASE','MAX'):
        result['stages'][stage]={}
        for name,weights in SCENARIOS.items():
            result['stages'][stage][name]=dict(
                application=evaluate_apps([w for w in apps[stage] if eligible(w['id'])],reference_apps,weights),
                boost=evaluate_boost([w for w in bs[stage] if eligible(w['id'])],reference_boost,BOOST_SCENARIOS[name]))
    result['experiments'],result['edge_cases']=experiments(reference_apps,reference_boost)
    result['parameter_sensitivity']=sensitivity(reference_apps,reference_boost)
    out.mkdir(parents=True)
    (out/'simulation.json').write_text(json.dumps(result,ensure_ascii=False,indent=2,allow_nan=False)+'\n',encoding='utf-8')
    if args.inventory:render_inventory(result,args.inventory)
    print(json.dumps(dict(policy=POLICY,application=len(result['stages']['MAX']['A_priorities']['application']['rows']),
                          boost=len(result['stages']['MAX']['A_priorities']['boost']['rows']),
                          output=str(out),inventory=str(args.inventory)),ensure_ascii=False))


if __name__=='__main__':main()
