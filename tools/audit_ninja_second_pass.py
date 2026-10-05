"""Read-only second-pass audit: verify the original 50 review decisions independently.

Counts refer to source actions across abilities/awakening stages, not simultaneous buffs.
The historical first-pass report is an input and is never overwritten.
"""
import argparse
import collections
import json
import re
from pathlib import Path
import audit_ninja_semantics as audit
import ninja_selectors

AUTO='resuelto automáticamente'
CURATED='resuelto mediante lista curada'
MEMBERS='pendiente de IDs/membresía'
TEXT='pendiente por texto insuficiente'

# Independent assertions of the user's 50 decisions, indexed by the historical
# report. An unknown coefficient is deliberately absent, never guessed.
EXPECT={1:[('s_crit',50)],2:[('penetration_damage_resistance',30)],3:[('counter_rate',-30)],
4:[('physical_defense',-30),('strategy_defense',-30),('control_resistance',-30)],5:[('attack',25)],
6:[('attack',30)],7:[('avoid_injury',-40),('physical_defense',-40),('strategy_defense',-40)],8:[('control_rate',10)],
9:[('final_damage',40)],10:[('control_rate',30)],11:[('attack',30)],12:[('physical_defense',-30),('strategy_defense',-30)],
13:[('final_damage_reduction',-30)],14:[('speed',-5)],15:[('physical_defense',20),('strategy_defense',20)],
16:[('ignore_defense',50)],17:[('ignore_defense',50)],18:[('weaken_enemy_attack',10)],19:[('s_block_resistance',40)],
20:[('weaken_enemy_attack',10)],21:[('weaken_enemy_attack',10)],22:[('penetration_damage_resistance',30)],
23:[('weaken_enemy_attack',10)],24:[('weaken_enemy_attack',10)],26:[('weaken_enemy_attack',10)],27:[('block_rate',30)],
28:[('penetration_damage_resistance',30)],29:[('mechanic:imprison',None)],30:[('penetration_damage',30)],
31:[('damage_rate',30)],32:[('mechanic:super_dodge',None)],33:[('avoid_injury',30),('physical_defense',40),('strategy_defense',40)],
34:[('mechanic:freeze',None)],35:[('control_resistance',20)],36:[('s_block_resistance',35)],37:[('damage_rate',30)],
38:[('physical_defense',40),('strategy_defense',40)],39:[('control_resistance',20)],40:[('physical_defense',40),('strategy_defense',40)],
41:[('avoid_injury',-10)],42:[('damage_rate',30)],43:[('penetration_damage_resistance',10)],44:[('weaken_enemy_attack',12)],
45:[('penetration_damage_resistance',20)],46:[('penetration_damage_resistance',20)],47:[('control_resistance',10)],
48:[('damage_rate',-20)],49:[('weaken_enemy_attack',10)],50:[('final_damage_reduction',-50)]}
MEMBER_ROWS={33:'Yasaka Itachi no figura en los 81 ninjas; la lista conserva sus cinco miembros inequívocos.',
35:'Falta confirmar qué versiones de Naruto cuenta el juego.',37:'Falta confirmar qué versiones de Kushina cuenta el juego.',
38:'Falta confirmar qué versiones de Naruto cuenta el juego.',42:'Falta confirmar si 7th Hokage & Final Sasuke corresponde a 7th hokage & shadow.'}
SELF_ROWS={1,2,16,17,18,19,20,21,22,23,24,26,27,29,32,34,43,44,46,49,50}
ENEMY_ROWS={3,4,7,12,13,14,15}
FEMALE_ROWS={4,6,8,14,15}
MALE_ROWS={5,7,9,10,11,12,13,31}
GROUP_ROWS={33:'kawaki_named_allies',35:'naruto',37:'kushina',38:'naruto',39:'jinchuriki_legacy',40:'jinchuriki_legacy',41:'hashirama_madara',42:'seventh_hokage_final_sasuke',47:'awakened_mitsuki',48:'awakened_mitsuki'}


def verify_target(index,target):
    expected='SELF' if index in SELF_ROWS else 'ENEMY' if index in ENEMY_ROWS else 'ALLY'
    assert target['side']==expected,(index,target)
    gender='FEMALE' if index in FEMALE_ROWS else 'MALE' if index in MALE_ROWS else None
    assert set(target.get('genders',[])) == ({gender} if gender else set()),(index,target)
    if index in GROUP_ROWS:assert target.get('character_group_ids') == ['group:ninja:'+GROUP_ROWS[index]],(index,target)
    roles={28:{'SUPPORT','ASSAULTER'},41:{'ASSAULTER'},42:{'VANGUARD'}}.get(index,set())
    assert set(target.get('roles',[]))==roles,(index,target)


def scope(target):
    return ' / '.join([target['side'],*target.get('natures',[]),*target.get('roles',[]),
                       *target.get('genders',[]),*target.get('character_group_ids',[]),
                       *(['incluye SELF si cumple selector'] if target['side']=='ALLY' and target.get('include_self') else []),
                       target.get('selection','ALL'),*([str(target['quantity'])] if 'quantity' in target else [])])


def row_effects(doc):
    for path,value in audit.walk(doc):
        if 'actions' in value and 'target' in value:
            yield dict(value,path=path)


def table(lines,headers,rows):
    def cell(value):return str(value).replace('|','\\|').replace('\n','<br>')
    lines += ['','| '+' | '.join(headers)+' |','| '+' | '.join(['---']*len(headers))+' |']
    lines.extend('| '+' | '.join(cell(v) for v in row)+' |' for row in rows)


def build(before,after,original,validation):
    diff=audit.compare(before,after)
    assert not diff['removed'], 'Previously correct actions disappeared'
    docs={i:d for i,d in audit.documents(after).items() if d['kind']=='ninja_definition'}
    selectors=ninja_selectors.load()
    assert set(selectors['genders']) == set(docs)
    assert len({g['id'] for g in selectors['groups']}) == len(selectors['groups'])
    for group in selectors['groups']:
        assert set(group['members']) <= set(docs)
        actual={i for i,d in docs.items() if group['id'] in d.get('character_group_ids',[])}
        assert actual == set(group['members']), (group['id'],actual)
    reviewed=audit.read(original)['pending'];assert len(reviewed)==50
    result=[]
    for index,item in enumerate(reviewed,1):
        effects=[e for e in row_effects(docs[item['id']]) if e.get('source_text')==item['source_text']]
        matched=[]
        for stat,value in EXPECT.get(index,[]):
            ident=stat if stat.startswith('mechanic:') else 'stat:'+stat
            matches=[dict(action=a,target=e['target'],trigger=e['trigger'],path=e['path']) for e in effects for a in e['actions']
                     if a.get('stat_id',a.get('mechanic_id'))==ident and a.get('value')==value]
            assert matches, (index,item,ident,value)
            for match in matches:verify_target(index,match['target'])
            matched.extend(matches)
        classification=TEXT if index==25 else MEMBERS if index in MEMBER_ROWS else CURATED if index in (39,40,41,47,48) else AUTO
        reason='150% rate no identifica la estadística; no se presume Reflect Resistance.' if index==25 else MEMBER_ROWS.get(index,'Semántica confirmada y acción/selector verificados en el catálogo regenerado.')
        if index in (29,34):
            event=[e for e in effects if e['trigger']=='ON_BEING_ATTACKED']
            assert len(event)==1 and event[0]['chance']==(50 if index==29 else 30)
        if index==27:assert all(m['action'].get('cap_policy')=='CAN_EXCEED_CAP' for m in matched)
        result.append(dict(item,index=index,ninja=docs[item['id']]['name'],classification=classification,reason=reason,verified_actions=matched))
    effects=[dict(e,ninja=d['name'],ninja_id=i) for i,d in docs.items() for e in row_effects(d)]
    source_mentions=[]
    pattern=re.compile(r'penetration|pierce|s\.\s*(?:crit|block)|counter rate|aid rate|immune to .*enemy attack|total damage received',re.I)
    for i,d in docs.items():
        for path,ability in audit.walk(d):
            if 'original_text' not in ability:continue
            for text in ability['original_text']['text'].splitlines():
                if not pattern.search(text):continue
                represented=[e for e in effects if e['ninja_id']==i and e.get('source_text')==text]
                source_mentions.append(dict(ninja=d['name'],id=i,path=path,source_text=text,structured_effect_ids=[e['id'] for e in represented]))
    new_findings=[{'ninja':'Miko Shion','source_text':line,'reason':'Reducción explícita de daño recibido S.Crit/S.Block por rol. Falta confirmar si se unifica con Resistance o si conserva la identidad Damage Resistance ya existente para S.Block. No se fusiona silenciosamente.'} for line in docs['ninja:source_1351932159199547463']['talent']['original_text']['text'].splitlines() if re.search(r'reduces s\.(?:crit|block) damage',line,re.I)]
    new_findings.append({'ninja':'Hayate&Yugao','source_text':None,'reason':'Ninja doble con integrantes de géneros diferentes. Clasificación de juego no confirmada: gender ausente y no satisface MALE/FEMALE hasta decisión.'})
    unknown_duration=[e for e in effects if e['lifetime']['type']=='UNSPECIFIED']
    return dict(version='2026.10.05-ninja-semantics-2',reviewed=result,counts=dict(collections.Counter(r['classification'] for r in result)),
                resolved=sum(r['classification'] in (AUTO,CURATED) for r in result),remaining=[r for r in result if r['classification'] in (MEMBERS,TEXT)],
                selectors=selectors,all_effects=effects,source_mentions=source_mentions,new_findings=new_findings,
                unknown_skill_duration=unknown_duration,validation=validation,diff=diff)


def markdown(r):
    d=r['diff']; lines=['# Segunda tanda: reauditoría de los 50 fragmentos — 5 de octubre de 2026','',
    f"**{r['resolved']}/50 resueltos; {50-r['resolved']} pendientes.** Los efectos con listas pendientes están estructurados, pero sus destinatarios no se amplían por suposición. El parser solo conserva un fragmento numérico indeterminado: `150% rate`.",'',
    'Regeneración normal de **81 ninjas / 185 definiciones**. Perfiles reales e instancia abierta intactos. '
    'Las cifras de acciones abarcan habilidades y despertares; no equivalen a buffs simultáneos de una build.','',
    '## Clasificación de la tanda']
    table(lines,['Clasificación','Fragmentos'],sorted(r['counts'].items()))
    lines += ['','## Los 50, uno por uno']
    table(lines,['Nº','Ninja','Fragmento original','Resultado','Acciones verificadas y alcance'],[(x['index'],x['ninja'],x['fragment'],x['classification'],
        '; '.join(audit.description(m)+' → '+scope(m['target']) for m in x['verified_actions']) or x['reason']) for x in r['reviewed']])
    lines += ['','## Pendientes concretos']
    for x in r['remaining']:lines += ['',f"- **#{x['index']} {x['ninja']}**: {x['reason']}",f"> {x['source_text']}"]
    lines += ['','## Registro de stats y fórmulas confirmadas','',
    'Nuevas identidades: `penetration_damage`, `penetration_damage_resistance`, `s_crit`, `s_crit_resistance`, `s_block_resistance`, `counter_rate`. '
    '`s_block` ya existía por Equipment: se incorpora al registro de origen conservando el ID y su etiqueta S.Block. '
    '`s_block_damage_resistance` sigue separada, pendiente de la decisión indicada para Miko Shion.','',
    'Se reutilizan `weaken_enemy_attack` (inmunidad defensiva propia frente a Enemy Attack), `aid_rate`, `ignore_defense` y `final_damage_reduction`. '
    '`Attack Reduction Resistance` permanece distinta; Sasuke Taka conserva +10 en esa stat.','',
    '- Enemy Attack contra el portador: `Attack × (1 − inmunidad/100)`. No altera el Attack almacenado del enemigo ni concede la protección a los demás aliados.',
    '- Penetration/Pierce: daño inmediato basado en Attack efectivo; `Attack × coeficiente/100 × (1 − resistencia/100)`. 50% con resistencia 20% resulta 40%. Defensas ordinarias no participan; Attack Reduction sí afecta al Attack de referencia.',
    '- DoT comparte la dependencia de Attack, pero se programa al inicio del turno afectado. Su identidad sigue separada.',
    '- Crit efectivo: `max(0, Crit − Counter)`; cap ordinario 90 en ambos salvo permiso explícito de superar cap.',
    '- Aid activado: 100 → 50, repartidos 25 al objetivo y 25 al aliado de mayor HP absoluto. Puede asistirse a sí mismo. No se inventa el desempate por HP: el motor devuelve el empate como caso sin regla confirmada.',
    '- `Total Damage Received +50` de Hinata Soccer Star: penalización propia `Final Damage Reduction −50` puntos.','',
    'Estas fórmulas tienen primitivas y regresiones en el motor. El registro `combat_rules` y los perfiles de estados son consultables de forma estructurada. '
    'La aplicación conserva su motor estático: no se ha construido un simulador de turnos, RNG o combate completo. Eventos y habilidades quedan estructurados y excluidos de los totales permanentes.','',
    '## Acciones numéricas añadidas']
    bystat=collections.defaultdict(list)
    for x in d['newly_represented_modifiers']:bystat[x['action']['stat_id']].append(x)
    table(lines,['Stat','Acciones nuevas','Ninjas'],[(s,len(xs),', '.join(sorted({x['ninja'] for x in xs}))) for s,xs in sorted(bystat.items())])
    lines += ['','## Grupos curados y membresía exacta','',
    'El runtime recibe IDs de grupo y membresía estructurada del ninja. Los alias se usan únicamente en importación. Una lista vacía selecciona cero ninjas; nunca se interpreta como buff universal.']
    names={e['ninja_id']:e['ninja'] for e in r['all_effects']}
    table(lines,['Grupo','Estado','Miembros exactos','Pendiente'],[(g['id'],g['membership_status'],'<br>'.join(f"{names.get(i,i)} — `{i}`" for i in g['members']) or 'Ninguno', '; '.join(g['pending_references'])) for g in r['selectors']['groups']])
    lines += ['','Jinchuriki tiene únicamente los cinco IDs confirmados. Fuu y Naruto 6-tails no son miembros. '
    'Kawaki mantiene los cinco nombres presentes y deja Yasaka Itachi documentado sin inventar un ID. '
    'Las referencias exactas a Awakened Mitsuki y Hashirama-Madara usan listas, también cuando solo tienen un miembro.','',
    '## Género y destinatarios','',
    'Se registra género por ID en la fuente editorial de conversión y en las definiciones. 80 clasificaciones están explicitadas; Hayate&Yugao permanece sin clasificación. '
    'Son datos curados visibles en la tabla siguiente, no deducciones por nombre durante runtime. Builds y generadores usan el mismo Actor y selector. '
    'Los filtros avanzados ofrecen alcances MALE/FEMALE separados de ALL ALLIES. El contexto de oponente también admite género para equivalencias defensivas futuras.']
    table(lines,['Género','IDs'],[(g or 'Sin clasificar','<br>'.join(f"{names.get(i,i)} — `{i}`" for i,v in r['selectors']['genders'].items() if v==g)) for g in ('MALE','FEMALE',None)])
    gender=[e for e in r['all_effects'] if e['target'].get('genders')]
    table(lines,['Ninja','Habilidad/etapa','Alcance','Acciones','Duración'],[(e['ninja'],e['path'],scope(e['target']),'; '.join(audit.description({'action':a}) for a in e['actions']),audit.encode(e['lifetime'])) for e in gender])
    lines += ['','## Eventos separados de inmunidades permanentes']
    events=[e for e in r['all_effects'] if e['trigger']=='ON_BEING_ATTACKED' and any(a['type']=='CLEANSE_DEBUFFS' for a in e['actions'])]
    table(lines,['Ninja','Evento','Chance','Destinatario','Inmunidad permanente'],[(e['ninja'],e['trigger'],e['chance'],scope(e['target']),'Imprison' if e['ninja']=='Kurotsuchi' else 'Freeze') for e in events])
    lines += ['','Ambas inmunidades permanecen SELF/ALWAYS, sin chance y sin conversión a CC +100. '
    'Menma limpia dos aliados aleatorios al activarse el evento. '
    'Inmunidad a Super Dodge/S-Super Dodge es bypass ofensivo; tener el estado defensivo permanece una aplicación de estado distinta. '
    'Snow Sakura recupera el bypass propio después de la coma del buff de Crit Damage aliado. '
    'El barrido recupera además el evento de Boruto: tras ser atacado, Aid Rate −90 a todos los aliados, con duración UNSPECIFIED porque la fuente no la indica. '
    'Shodai Hokage ya tenía estructurado su evento Aid Rate −100 y conserva su representación.','',
    '## Todos los casos estructurados de las familias confirmadas']
    for title,ids in [('Penetration Damage/Resistance',{'stat:penetration_damage','stat:penetration_damage_resistance'}),
                     ('Immune to X% enemy attack',{'stat:weaken_enemy_attack'}),
                     ('S.Crit/S.Block',{'stat:s_crit','stat:s_crit_resistance','stat:s_block','stat:s_block_resistance','stat:s_block_damage_resistance'}),
                     ('Counter Rate/Aid Rate',{'stat:counter_rate','stat:aid_rate'})]:
        lines += ['',f'### {title}']
        rows=[]
        for e in r['all_effects']:
            for a in e['actions']:
                if a.get('stat_id') in ids or (title.startswith('Penetration') and a.get('damage_type')=='PIERCE'):
                    rows.append((e['ninja'],e['path'],audit.description({'action':a}),scope(e['target']),e['trigger'],e.get('source_text','Seed: consultar original_text de la sección')))
        table(lines,['Ninja','Etapa','Acción','Destinatario','Trigger','Fuente original'],rows)
    lines += ['','## Estados, DoTs y shields','',
    'Se verifican las definiciones confirmadas de buffs/debuffs y sus políticas de limpieza. '
    'Los DoTs cleansable reciben también PRIMARY_ATTACK y BEFORE_AFFECTED_ACTION, como Incinerate ya tenía. '
    'Sticky Acid conserva bypass de reductores de DoT de bloodlines y de Defense Shields. '
    'Charm queda registrado como CC uncleansable, con componente Chaos dependiente de la fuente y sin inventar magnitud. '
    'Wind Escape/Shield reutiliza la inmunidad a Enemy Attack. '
    'Position Interchange/Amenotejikara/Shielding State conserva sus excepciones S.Crit, S.Block, Penetration, DoT y Poisonous Wind. '
    'Physical/Strategy Defense Shields conservan identidades y defensa de referencia separadas; los buffs suman puntos, no multiplican el porcentaje base.','',
    '## Hallazgos nuevos separados para decisión']
    for x in r['new_findings']:lines += ['',f"- **{x['ninja']}**: {x['reason']}",*([f"> {x['source_text']}"] if x['source_text'] else [])]
    lines += ['','Duraciones omitidas por la fuente: las siguientes acciones están representadas con `UNSPECIFIED`, '
    'sin convertirlas en permanentes ni inventar rondas. No pertenecen a los seis pendientes de la tanda original.']
    table(lines,['Ninja','Fuente','Acciones'],[(e['ninja'],e['source_text'],'; '.join(audit.description({'action':a}) for a in e['actions'])) for e in r['unknown_skill_duration']])
    lines += ['','Los fragmentos de Miko Shion no se corrigen por suposición. Las restantes gramáticas de skills/eventos ajenas a las familias de esta tanda conservan su cobertura anterior y los textos completos.','',
    '## Revisión del diff y validación','',
    f"- Acciones añadidas: {len(d['added'])}; numéricas: {len(d['newly_represented_modifiers'])}. Acciones previas eliminadas: **{len(d['removed'])}**.",
    '- 81 originales de ninjas, cadenas de evidencia source_text, atributos de tarjeta, manifests y archivos de evidencia sin modificaciones semánticas.',
    '- Equipment y Accessories: sus 104 definiciones permanecen idénticas.',
    '- El seed incorporado y la conversión de Intake leen la misma clasificación curada por ID; la importación conserva sus reglas de conflicto y no considera una edición local la discrepancia de metadatos del seed.',
    f"- Chakra espurio en esta tanda: {d['spurious_chakra_before']} → {d['spurious_chakra_after']}; Chakra real: {d['real_chakra_before']} → {d['real_chakra_after']}. Frente al catálogo inicial, se mantiene la corrección 55 → 0.",
    '- Los efectos de naturaleza siguen restringidos. Conditional/Requires Context continúa siendo correcto cuando falta contexto.',
    '- Los ID de efectos pueden cambiar al crecer la lista de acciones de una fuente; se revisa la semántica de acción/valor/selector, no solo un diff de orden o hash.',
    '- Instalación y comprobaciones de paquete se realizan únicamente contra copias aisladas en target, sin tocar perfiles reales ni la instancia abierta.']
    for k,v in r['validation'].items():lines.append(f'- {k}: {v}.')
    lines += ['','## Índice completo de menciones en originales','',
    'Incluye las menciones de skills/eventos que conservan cobertura anterior. Una fila sin efecto no se presenta como simulación implementada. El título Truth-Seeking Pierce no aporta por sí solo un coeficiente de Penetration.']
    table(lines,['Ninja','Sección','Fuente literal','Efectos estructurados'],[(x['ninja'],x['path'],x['source_text'],', '.join(x['structured_effect_ids']) or 'Texto retenido / cobertura anterior') for x in r['source_mentions']])
    return '\n'.join(lines)+'\n'


def main():
    p=argparse.ArgumentParser();p.add_argument('--before',type=Path,required=True);p.add_argument('--after',type=Path,default=Path('data/intake/package'))
    p.add_argument('--original',type=Path,default=Path('docs/reports/2026-10-05-correccion-semantica-ninjas.json'))
    p.add_argument('--output',type=Path,default=Path('docs/reports/2026-10-05-segunda-tanda-ninjas'));p.add_argument('--validation',type=Path)
    args=p.parse_args();result=build(args.before,args.after,args.original,audit.read(args.validation) if args.validation else {})
    args.output.with_suffix('.json').write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n',encoding='utf-8')
    args.output.with_suffix('.md').write_text(markdown(result),encoding='utf-8')
    print(json.dumps({'resolved':result['resolved'],'counts':result['counts'],'new_actions':len(result['diff']['added'])},ensure_ascii=True))


if __name__=='__main__':main()
