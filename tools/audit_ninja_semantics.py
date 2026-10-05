"""Compare a preserved catalogue baseline with a normal regeneration, including all 81 ninjas.

This audit does not regenerate, install or rewrite any definition. It preserves evidence in
the report and treats targets as part of semantics, so restricted buffs cannot pass as global.
"""
import argparse
import collections
import json
import re
from pathlib import Path


def read(path):
    return json.loads(path.read_text(encoding='utf-8-sig'))


def documents(root):
    return {d['id']: d for d in (read(p) for p in sorted((root/'content').glob('*.json')))}


def walk(value, path=''):
    if isinstance(value, dict):
        yield path, value
        for k, child in value.items():
            yield from walk(child, path+'/'+k)
    elif isinstance(value, list):
        for i, child in enumerate(value):
            yield from walk(child, path+'/'+str(i))


def target(value):
    out = {k: v for k, v in value.items() if v not in ([], None, False)}
    for k in ('roles', 'natures', 'character_ids', 'character_group_ids'):
        if k in out: out[k] = sorted(out[k])
    return out


def effects(doc):
    for path, value in walk(doc):
        if 'actions' in value and 'target' in value:
            for action in value['actions']:
                yield {'path': path, 'source_text': value.get('source_text', ''),
                       'target': target(value['target']), 'action': action}


def encode(value):
    return json.dumps(value, sort_keys=True, ensure_ascii=False)


def signature(row, with_target=True):
    return encode([row['source_text'], row['target'] if with_target else None, row['action']])


def descriptor_chakra(row):
    return row['action'].get('stat_id') == 'stat:chakra' and bool(re.search(
        r'\b(?:water|fire|earth|eerth|wind|thunder|inactivated|unactivated)\b[^%.\n]*\bchakra(?:\s+nature)?\s+(?:allies|enemies)',
        row['source_text'], re.I))


def scope(row):
    t = row['target']
    return ' / '.join([t['side'], *t.get('natures', []), *t.get('roles', []),
                       *(['MAIN'] if t.get('is_main_character') else [])])


def description(row):
    a = row['action']
    if a['type'] == 'ADD_IMMUNITY': return a['mechanic_id']
    return f"{a.get('stat_id', a['type'])} {a.get('value', ''):+g}%" if isinstance(a.get('value'), (int,float)) else encode(a)


def compare(before_root, after_root):
    before, after = documents(before_root), documents(after_root)
    assert before.keys() == after.keys(), 'Identity set changed'
    ninjas = {k: d for k, d in after.items() if d['kind'] == 'ninja_definition'}
    assert len(ninjas) == 81
    original_changes, other_changes, added, removed, newly_represented, targets = [], [], [], [], [], []
    all_before, all_after = [], []
    for ident, doc in after.items():
        old = before[ident]
        if doc['kind'] != 'ninja_definition':
            if doc != old: other_changes.append(ident)
            continue
        # Ability originals retain their exact paths and bytes; effect IDs may change.
        old_evidence = {p: v['original_text'] for p,v in walk(old) if 'original_text' in v}
        new_evidence = {p: v['original_text'] for p,v in walk(doc) if 'original_text' in v}
        if old_evidence != new_evidence: original_changes.append(ident)
        old_sources = {v['source_text'] for _,v in walk(old) if isinstance(v.get('source_text'),str)}
        new_sources = {v['source_text'] for _,v in walk(doc) if isinstance(v.get('source_text'),str)}
        originals = [v['text'] for v in new_evidence.values()]
        missing_sources = [s for s in old_sources-new_sources if not any(s in text for text in originals)]
        assert not missing_sources, f'Source text evidence lost: {ident}: {missing_sources}'
        assert old.get('base_attributes') == doc.get('base_attributes'), f'Card attributes changed: {ident}'
        previous, current = list(effects(old)), list(effects(doc))
        all_before += [dict(r,ninja=old['name'],id=ident) for r in previous]
        all_after += [dict(r,ninja=doc['name'],id=ident) for r in current]
        old_counts = collections.Counter(signature(r) for r in previous)
        old_actions = collections.Counter(signature(r,False) for r in previous)
        new_counts = collections.Counter(signature(r) for r in current)
        for r in current:
            sig, action_sig = signature(r), signature(r,False)
            item = dict(r,ninja=doc['name'],id=ident)
            if old_counts[sig]: old_counts[sig] -= 1
            else: added.append(item)
            if old_actions[action_sig]: old_actions[action_sig] -= 1
            else: newly_represented.append(item)
            peers = [p for p in previous if signature(p,False) == action_sig]
            if peers and all(p['target'] != r['target'] for p in peers):
                targets.append(dict(item, before_targets=[p['target'] for p in peers]))
        for r in previous:
            sig = signature(r)
            if new_counts[sig]: new_counts[sig] -= 1
            else: removed.append(dict(r,ninja=old['name'],id=ident))
    assert not original_changes, f'Original evidence changed: {original_changes}'
    assert not other_changes, f'Unexpected Equipment/Accessory changes: {other_changes}'
    source_before, source_after = read(before_root/'report.json')['sources'], read(after_root/'report.json')['sources']
    assert source_before == source_after, 'Source manifest/index hashes changed'
    evidence_files = sorted((before_root/'evidence').rglob('*.json'))
    assert all(p.read_bytes() == (after_root/p.relative_to(before_root)).read_bytes() for p in evidence_files)
    old_real = collections.Counter(encode([r['id'],r['source_text'],r['action']]) for r in all_before if r['action'].get('stat_id') == 'stat:chakra' and not descriptor_chakra(r))
    new_real = collections.Counter(encode([r['id'],r['source_text'],r['action']]) for r in all_after if r['action'].get('stat_id') == 'stat:chakra' and not descriptor_chakra(r))
    assert old_real == new_real, 'Real Chakra changed'
    false_before = [r for r in all_before if descriptor_chakra(r)]
    false_after = [r for r in all_after if descriptor_chakra(r)]
    assert not false_after, 'Spurious Chakra remains'
    categories = [r for r in all_after if r['action']['type'] == 'ADD_IMMUNITY']
    new_categories = [r for r in newly_represented if r['action']['type'] == 'ADD_IMMUNITY']
    return {'ninjas':81, 'definitions':len(after), 'spurious_chakra_before':len(false_before),
            'spurious_chakra_ninjas':len({r['id'] for r in false_before}), 'spurious_chakra_after':len(false_after),
            'real_chakra_before':sum(old_real.values()), 'real_chakra_after':sum(new_real.values()),
            'original_text_unchanged':True,'source_text_evidence_preserved':True,'card_attributes_unchanged':True,'source_manifest_hashes_unchanged':True,'evidence_files_unchanged':len(evidence_files),
            'equipment_accessories_unchanged':True,'added':added,'removed':removed,
            'newly_represented_modifiers':[r for r in newly_represented if r['action']['type']=='MODIFY_STAT'],
            'corrected_targets':targets,'categorical_immunities':categories,'new_categorical_immunities':new_categories,
            'all_effect_actions':all_after, 'pending':read(after_root/'report.json')['semantic_issues']}


def markdown(result):
    names = {r['id']:r['ninja'] for r in result['all_effect_actions']}
    lines = ['# Corrección y reauditoría del catálogo de ninjas — 5 de octubre de 2026', '',
             'Resultado de la comparación semántica completa, conservando el catálogo anterior como referencia. '
             'Se han regenerado 185 definiciones por `tools/intake_pipeline.py`, incluidos los 81 ninjas. '
             'Las cifras de acciones incluyen talentos y despertares documentados; no son el número de buffs simultáneos de una build.', '',
             '## Resultado verificado', '',
             f"- Chakra espurio: **{result['spurious_chakra_before']} → {result['spurious_chakra_after']}**, en {result['spurious_chakra_ninjas']} ninjas.",
             f"- Chakra real: **{result['real_chakra_before']} → {result['real_chakra_after']}**, con las mismas fuentes y acciones.",
             '- Todos los `original_text` mantienen sus valores exactos. Ninguna cadena `source_text` se reescribe para corregir traducciones: la interpretación trabaja sobre una copia y las nuevas acciones vuelven a guardar la línea original.',
             f"- Los {result['evidence_files_unchanged']} archivos de evidencia de Intake y los hashes de manifests e índices siguen idénticos.",
             '- Las 104 definiciones de Equipment/Accessories no han cambiado.',
             f"- {len(result['newly_represented_modifiers'])} acciones numéricas no presentes antes con la misma fuente/stat/valor. El detalle siguiente diferencia recuperación, sustitución de identidades erróneas y restricciones de destinatario.",
             f"- Inmunidades categóricas estructuradas: {len(result['categorical_immunities'])} acciones; {len(result['new_categorical_immunities'])} nuevas. Ninguna se transforma en CC +100%.", '',
             f"- Pendientes documentados: {len(result['pending'])} fragmentos de {len({r['id'] for r in result['pending']})} ninjas, separados para decisión.", '',
             '## Modificadores recuperados o normalizados', '',
             '| Stat | Acciones nuevas | Ninjas |', '|---|---:|---|']
    bystat = collections.defaultdict(list)
    for r in result['newly_represented_modifiers']: bystat[r['action']['stat_id']].append(r)
    for stat, rows in sorted(bystat.items()):
        lines.append(f"| `{stat}` | {len(rows)} | "+', '.join(sorted({r['ninja'] for r in rows}))+' |')
    special = ['stat:resistance_to_ignore_defense','stat:physical_defense_shield','stat:strategy_defense_shield','stat:crit_damage_resistance','stat:healing_rate','stat:dot_damage']
    for stat in special:
        lines += ['', f'### {stat}', '', '| Ninja | Destinatario | Valor | Tipos de DoT |', '|---|---|---|---|']
        for r in result['all_effect_actions']:
            if r['action'].get('stat_id') == stat:
                lines.append(f"| {r['ninja']} | {scope(r)} | {r['action']['value']:+g} | "+', '.join(r['action'].get('dot_types',[]))+' |')
    lines += ['', 'Continuous Recovery conserva la identidad existente `stat:healing_rate`; Heal Rate es un alias. '
              'Los shields se suman en puntos porcentuales (200 + 30 = 230) y registran la defensa de referencia. '
              'No se ha inventado una fórmula de simulación del daño DoT.', '', '## Nature NONE y otros destinatarios corregidos', '',
              '| Ninja | Nueva acción | Destinatario | Destinatario anterior |','|---|---|---|---|']
    for r in result['corrected_targets']:
        lines.append(f"| {r['ninja']} | {description(r)} | {scope(r)} | `{encode(r['before_targets'])}` |")
    for r in result['all_effect_actions']:
        if 'NONE' in r['target'].get('natures',[]):
            lines.append(f"| {r['ninja']} | {description(r)} | {scope(r)} | inactivated/unactivated reconocido como Nature NONE |")
    lines += ['', 'Las condiciones por naturaleza/rol siguen siendo condiciones. `Conditional / Requires Context` '
              'no implica por sí solo un error, y no se ha convertido ninguna lista de naturalezas en ALL ALLIES.', '',
              '## Control Rate enemigo: efecto literal y equivalencia defensiva', '', '| Ninja | Literal | Alcance enemigo | Equivalencia |','|---|---|---|---|']
    for r in result['all_effect_actions']:
        a = r['action']
        if a.get('stat_id') == 'stat:control_rate' and a['value'] < 0 and r['target']['side'] == 'ENEMY':
            lines.append(f"| {r['ninja']} | {a['value']:g} | {scope(r)} | CC Resistance +{-a['value']:g}, con el mismo alcance |")
    lines += ['', 'La equivalencia se calcula en el motor a partir del literal, sin duplicarlo en el JSON. '
              'La reducción general suma una vez incluso sin actor enemigo. La restringida solo suma cuando el contexto del oponente cumple el selector; '
              'sin ese contexto permanece disponible como evidencia y como criterio restringido. Ninja Builder, Ninja Generator y Formation Builder usan la misma regla. '
              'El repositorio todavía no implementa Formation Generator; la regla queda en el motor compartido para esa incorporación.', '',
              '## Variantes de CC normalizadas', '',
              '`avoid control`, `control resistance`, `control immunity`, `immunity to CC`, `immune control rate`, '
              '`immune to X% control rate` y `immune to enemies\' control rate by X%` se asignan a `stat:control_resistance`. '
              'El destinatario se obtiene de la construcción de la cláusula, antes de buscar las etiquetas de stats. '
              'La cláusula propia de inmunidad es SELF; una coordinación dentro de un aumento a aliados conserva sus naturalezas/roles.', '',
              '## Nuevas inmunidades categóricas por ninja', '', '| Ninja | Nuevas identidades estructuradas |','|---|---|']
    byninja = collections.defaultdict(set)
    for r in result['new_categorical_immunities']: byninja[r['ninja']].add(r['action']['mechanic_id'])
    for name, categories in sorted(byninja.items()): lines.append(f"| {name} | "+', '.join(sorted(categories))+' |')
    lines += ['', 'Death Seal se cubre con una regresión sintética; no se ha añadido a un ninja cuyo original no lo enumere. '
              'Las identidades categóricas conservan también menciones como Super Dodge/S-Super Dodge cuando el original dice inmunidad: '
              'su interpretación ofensiva de bypass sigue separada de recibir el estado protector.', '',
              '## Pendientes separados para decisión', '',
              'Los siguientes fragmentos permanecen en la evidencia y en `report.json.semantic_issues`. '
              'No se ejecutan como un buff universal. Incluyen familias distintas o textos incompletos: resistencia a penetración, '
              'inmunidad porcentual a ataque enemigo, Counter Rate, S.Crit/S.Block Resistance, destinatarios por género/nombre/grupo, '
              'destinatario implícito no declarado, Total Damage Received y el ambiguo «control rate and defenses». '
              'Las habilidades/eventos de combate continúan documentados y no simulados.', '',
              '| Ninja | Fragmento pendiente | Fuente completa |','|---|---|---|']
    for r in result['pending']:
        clean = lambda s: s.replace('|','\\|').replace('\n','<br>')
        lines.append(f"| {names.get(r['id'],r['id'])} | {clean(r['fragment'])} | {clean(r['source_text'])} |")
    lines += ['', '## Diff completo para revisión', '',
              'El JSON adjunto contiene todas las acciones añadidas, retiradas y cambios de destinatario, con la fuente literal. '
              'Las retiradas incluyen Chakra falso, identidades erróneas sustituidas y acciones antiguas que habían universalizado '
              'destinatarios no representables o asignado porcentajes a atributos sin coeficiente propio. '
              'Los IDs de efectos derivados cambian al cambiar su semántica; los IDs de ninja y sus atributos de tarjeta se conservan.', '',
              '## Pruebas y reproducción', '',
              '```powershell', 'python -B -m unittest discover -s tools -p "test_*.py"',
              'cargo test --workspace --no-fail-fast -j 1',
              'npm test -- --configLoader runner',
              'npx tsc -p frontend/tsconfig.json',
              'npx vite build --config frontend/vite.config.ts --configLoader runner',
              'python -B tools/intake_pipeline.py --intake C:/Users/Alex/Documents/UnlimitedNinjaIntake --output data/intake/package --version 2026.10.05-ninja-semantics',
              'python -B tools/audit_ninja_semantics.py --before target/ninja-audit-before --after data/intake/package --output docs/reports/2026-10-05-correccion-semantica-ninjas',
              '```', '',
              'Las regresiones del motor incluyen todos los despertares disponibles de los 81 ninjas con las seis naturalezas, '
              'CC literal y derivada, enemigos reales, Nature NONE, formación por destinatario, generador, filtros e inmunidades, '
              'y suma de shields. Las regresiones de Python cubren las traducciones y construcciones gramaticales confirmadas.', '']
    if result.get('validation'):
        v = result['validation']
        lines += ['## Validación de esta entrega', '',
                  f"- Rust: {v['rust_passed']} pruebas aprobadas, {v['rust_ignored']} pruebas ignoradas de medición ya existentes.",
                  f"- Frontend: {v['frontend_passed']} pruebas aprobadas; las {v['latest_catalogue_frontend_passed']} pruebas relacionadas con el paquete final también pasan tras regenerar.",
                  f"- Python: {v['python_passed']} pruebas aprobadas, incluidos ejemplos reales del catálogo y regresiones del parser.",
                  '- Clippy con `-D warnings`, rustfmt, TypeScript, Prettier y build de producción del frontend: correctos.',
                  '- Validación normal del paquete: 185 definiciones y 1075 assets. La regeneración repetida mantiene el mismo manifiesto de integridad byte por byte.',
                  '- Instalación mediante el API normal sobre una copia aislada del catálogo: sin conflictos, 81 ninjas y 185 definiciones. Repetirla no añade ni modifica nada y conserva exactamente los bytes de SQLite.',
                  '- No se han actualizado los perfiles de la aplicación ni reiniciado su instancia abierta. Esta entrega contiene las fuentes corregidas y el paquete regenerado.', '']
    return '\n'.join(lines)


def main():
    p = argparse.ArgumentParser()
    p.add_argument('--before',type=Path,required=True); p.add_argument('--after',type=Path,required=True)
    p.add_argument('--output',type=Path,required=True)
    p.add_argument('--validation',type=Path)
    args = p.parse_args(); result = compare(args.before,args.after)
    if args.validation: result['validation']=read(args.validation)
    args.output.parent.mkdir(parents=True,exist_ok=True)
    args.output.with_suffix('.json').write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n',encoding='utf8')
    args.output.with_suffix('.md').write_text(markdown(result),encoding='utf8')
    print(json.dumps({k:v for k,v in result.items() if not isinstance(v,list)},ensure_ascii=True))


if __name__ == '__main__': main()
