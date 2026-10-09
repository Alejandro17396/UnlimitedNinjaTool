"""Readable focused results, generated from experiment outputs rather than expectations."""
import argparse
from collections import Counter
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def render(data, hard):
    lines = ['# B — resultados de las comprobaciones focalizadas', '',
             f"Política experimental `{data['policy']}`. No integrada en la aplicación.", '',
             f"Fuente real Rust: `{data['source']}` · SHA-256 `{data['source_sha256']}`.", '',
             'Los Scores son índices comparativos, no probabilidades. Boost disponible y potencial tienen poblaciones separadas; sus Scores/bandas no son intercambiables.', '']
    for stage, v in data['stages'].items():
        lines += [f'## {stage}: todos los aplicadores', '',
                  '| Ninja | Score B original → propuesto | Banda original → propuesta | Foco | Intentos principales / complementarios | Tasa nominal principal |',
                  '|---|---:|---|---|---:|---:|']
        rows = {r['witness']['id']: r for r in v['application']['rows']}
        for c in v['application_changes']:
            w = rows[c['id']]['witness']
            rate = 'ausente (DIRECT)' if w['rate'] is None else f"{w['rate']:g}"
            lines.append(f"| {c['name']} | {c['old_score']:.3f} → {c['new_score']:.3f} | {c['old_band']} → {c['new_band']} | {w['mode']} | {w['attempts']:g} / {w.get('complement_mass',0):g} | {rate} |")
        lines += ['', f"Distribución: {dict(Counter(r['classification']['band'] for r in rows.values()))}.", '']
        for route, b in v['boost'].items():
            lines += [f'### Boost {route}', '',
                      '| Ninja | Puntos compatibles/locales | Score original → nuevo | Banda original → nueva | Certifica mínimo disponible |',
                      '|---|---:|---:|---|---|']
            prior = {r['witness']['id']: r for r in v['original_boost']['rows']}
            for r in b['rows']:
                w = r['witness']; old = prior[w['id']]
                lines.append(f"| {w['name']} | {w['magnitude']:g} | {old['score']:.3f} → {r['score']:.3f} | {old['classification']['band']} → {r['classification']['band']} | {'Sí, para un receptor compatible en el contexto' if w['certifies_available_minimum'] else 'No; potencial'} |")
            lines += ['', f"Referencias de magnitud: {b['reference_components']['magnitude']}.", '']
    lines += ['## Casos sintéticos coherentes', '',
              '| Caso | Score / banda nueva | Modo principal | N principal / X restante | Peor percentil al retirar un bloque |',
              '|---|---:|---|---:|---:|']
    for name, case in data['synthetics'].items():
        for r in case['rows']:
            w = r['witness']
            lines.append(f"| {name} | {r['score']:.3f} / {r['classification']['band']} | {w['mode']} | {w['attempts']:g} / {w.get('complement_mass',0):g} | {r['leave_one_block_out_min_percentile']:.4f} |")
    lines += ['', 'En balanced4 y balanced6 el algoritmo selecciona tres/cuatro intentos principales y mantiene uno/dos como complementos. Todos los cuatro/seis intentos originales permanecen en la evidencia. El caso count100 es un vector agregado de estrés explícito; los demás se extraen de skills/contextos sintéticos declarativos completos.', '',
              '## Cohortes especiales', '', '| Pool | Nº ninjas | Primera fila / banda | Distribución |', '|---|---:|---|---|']
    for name, case in data['pool_cases'].items():
        top = case['rows'][0]
        lines.append(f"| {name} | {len(case['rows'])} | {top['witness']['name']} / {top['classification']['band']} | {dict(Counter(r['classification']['band'] for r in case['rows']))} |")
    lines += ['', '## Sensibilidad local', '', '| Caso | Mayor cambio absoluto de Score existente | Cambios de banda |', '|---|---:|---|']
    for name, case in data['sensitivity'].items():
        old = [r for r in case['changes'] if r['old_score'] is not None]
        changes = [f"{r['name']}: {r['old_band']}→{r['new_band']}" for r in old if r['old_band'] != r['new_band']]
        lines.append(f"| {name} | {max(abs(r['new_score']-r['old_score']) for r in old):.6f} | {'; '.join(changes) or 'Ninguno'} |")
    lines += ['', '### Aislando el suavizado numérico', '', '| Ninja | Score con midrank duro → suave | Banda dura → suave |', '|---|---:|---|']
    prior = {r['witness']['id']: r for r in hard['stages']['MAX']['application']['rows']}
    for r in data['stages']['MAX']['application']['rows']:
        old = prior[r['witness']['id']]
        lines.append(f"| {r['witness']['name']} | {old['score']:.5f} → {r['score']:.5f} | {old['classification']['band']} → {r['classification']['band']} |")
    lines += ['', '## Período desde 2023', '']
    for mode in ('FULL_CATALOGUE', 'SELECTED_PERIOD'):
        result = data['period_checks'][mode]
        app = result['application']; boost = result['boost']
        lines += [f"{mode}: {len(app['rows'])} aplicadores; referencia App n={app['reference_scores']['n']}; Boost disponible n={boost['available']['reference_scores']['n']}, potencial n={boost['potential']['reference_scores']['n']}.", '']
    return '\n'.join(lines).rstrip() + '\n'


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('simulation', type=Path)
    p.add_argument('hard_midrank', type=Path)
    p.add_argument('report', type=Path)
    args = p.parse_args()
    if not args.report.resolve().is_relative_to(ROOT / 'docs/reports'):
        raise SystemExit('Report must stay under docs/reports')
    args.report.write_text(render(json.loads(args.simulation.read_text(encoding='utf-8')),
                                  json.loads(args.hard_midrank.read_text(encoding='utf-8'))), encoding='utf-8')
    print(str(args.report))


if __name__ == '__main__':
    main()
