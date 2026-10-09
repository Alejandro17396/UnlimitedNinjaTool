"""Readable diagnostic only. Reads real Rust output; never edits catalogue data or assigns bands."""
import argparse
from collections import Counter
import hashlib
import json
from pathlib import Path
import statistics


def n(value):
    return f"{value:g}" if isinstance(value, (int, float)) else str(value)


def histogram(values):
    return "; ".join(f"{n(v)}: {count}" for v, count in sorted(Counter(values).items()))


def distribution(values):
    if not values:
        return "Sin población positiva"
    q1, median, q3 = statistics.quantiles(values, n=4, method="inclusive")
    return f"n={len(values)}; Q1={n(q1)}; mediana={n(median)}; Q3={n(q3)}; IQR={n(q3-q1)}; límite superior Tukey={n(q3+1.5*(q3-q1))}"


def best(row):
    return max(row["contexts"], key=lambda c: max((r["own_points"] for r in c["own_rates"]), default=0))


def target(t):
    result = t["selection"]
    if t.get("quantity"):
        result += f" {t['quantity']}"
    if t.get("ranking_key"):
        result += f" por {t['ranking_key']}"
    restrictions = []
    for k in ["roles", "genders", "natures", "combat_types", "character_ids", "character_group_ids"]:
        if t.get(k):
            restrictions.append(f"{k}={','.join(t[k])}")
    return result + (" · " + "; ".join(restrictions) if restrictions else "")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("diagnostic", type=Path)
    parser.add_argument("report", type=Path)
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[1]
    report = args.report.resolve()
    if not report.is_relative_to(root / "docs" / "reports"):
        raise SystemExit("Report must stay inside this workspace's docs/reports")
    raw = args.diagnostic.read_bytes()
    data = json.loads(raw)
    stages = {stage: [c for c in data["candidates"] if c["stage"] == stage] for stage in ["BASE", "MAX"]}
    boosts = {stage: data["boost_queries"][i]["cards"] for i, stage in enumerate(stages)}
    boost_maps = {stage: {c["entity"]["id"]:c for c in rows} for stage,rows in boosts.items()}
    def boost_points(card):
        return max((w["cc"].get("boost_points") or 0 for w in card["witnesses"]), default=0)
    lines = ["# Mechanical Impact CC — diagnóstico completo del motor", "", "2026-10-09. Informe reproducible de componentes; **no asigna bandas**.", "", f"Entrada real: `{args.diagnostic.as_posix()}`. SHA-256: `{hashlib.sha256(raw).hexdigest()}`.", f"Modelo: `{data['model']}`. Política: `{data['cc_policy']}`. Calibración aprobada: `false`.", "", "Origen: paquete `data/intake/package` → DiscoveryIndex → mechanical_cc::context y discover_mechanical. No se lee ni modifica el perfil personal. BASE/MAX son consultas separadas; las seis naturalezas son builds controlables, no seis ninjas ni seis aportes sumados.", ""]
    for stage, rows in stages.items():
        dealers = [c for c in rows if best(c)["application"]["dealer"]]
        apps = [a for c in dealers for a in best(c)["application"]["applications"]]
        modes = Counter(a["attempt"]["application"]["type"] for a in apps)
        or_groups = {a["attempt"]["choice"]["group_id"] for a in apps if a["attempt"].get("choice")}
        maxima = [max(r["nominal_points"] for r in best(c)["own_rates"]) for c in dealers if best(c)["own_rates"]]
        positive_boost = [boost_points(c) for c in boosts[stage] if boost_points(c)>0]
        both = set(c["entity"]["id"] for c in dealers) & set(boost_maps[stage])
        lines += [f"## {stage}: cobertura y distribuciones", "", f"{len(rows)} ninjas; {len(dealers)} aplicadores; {len(apps)} aplicaciones ({modes['RATE_BASED']} RATE_BASED, {modes['DIRECT']} DIRECT, {modes['UNKNOWN']} UNKNOWN); {len(or_groups)} grupos OR; {len(set(a['status_id'] for a in apps))} estados.", f"{len(boosts[stage])} potenciadores potenciales; {len(positive_boost)} con beneficio positivo compatible antes de la skill en la pareja testigo; {len(boosts[stage])-len(positive_boost)} únicamente condicionados/restringidos. {len(both)} candidatos cumplen ambas funciones nominales.", "", "Una observación por ninja, no por rama OR: máximo RATE_BASED nominal propio en una build compatible (descriptor, no puntuación):", f"- {distribution(maxima)}.", f"- Frecuencias: {histogram(maxima)}.", "", "Potenciación disponible: mayor mejora compatible de una aplicación RATE_BASED de otro aliado en el contexto testigo; no suma tasas de distintos CC:", f"- {distribution(positive_boost)}.", f"- Frecuencias positivas: {histogram(positive_boost)}.", f"- {len(rows)-len(positive_boost)} fuentes sin mejora positiva disponible en ese contexto, incluidas las condicionadas. Los ceros no entran en el cálculo de magnitud positiva, pero se conservan en la cobertura.", "", "Los máximos siguientes se describen por skill; no se suman skills ni se confunden intentos con objetivos alcanzados:", f"- Máximo de intentos globales de una skill por aplicador: {histogram([max(u['global_attempts'] for u in best(c)['application']['units']) for c in dealers])}.", f"- Máximo global no limpiable: {histogram([max(u['persistent_global_attempts'] for u in best(c)['application']['units']) for c in dealers])}.", ""]
    lines += ["## Referencias de apertura, separadas por magnitud y rol", "", "Ficha y growth no dependen aquí de la etapa. Referencia descriptiva: aplicadores activos MAX; los percentiles son ECDF con medio peso para empates, sin convertirse en banda ni en Speed final.", "", "| Rol | Aplicadores | Agility de ficha: mediana | Growth: mediana | Growth: distribución |", "|---|---:|---:|---:|---|"]
    by_role = {}
    for row in stages["MAX"]:
        cc = best(row)
        if cc["application"]["dealer"] and cc["application"]["agility"]:
            by_role.setdefault(cc["application"]["role"],[]).append(cc["application"]["agility"])
    for role,attrs in sorted(by_role.items()):
        lines.append(f"| {role} | {len(attrs)} | {n(statistics.median(a['value'] for a in attrs))} | {n(statistics.median(a['growth'] for a in attrs))} | {histogram([a['growth'] for a in attrs])} |")
    lines += ["", "Supporter conserva su indicador favorable de escalado; Assaulter y Vanguard permanecen elegibles. Los modificadores propios de Speed/Agility y de apertura de la pareja se conservan con sus selectores, disponibilidad y condiciones en el JSON. No se suman con estas magnitudes.", "", "## Inventario de los 81 candidatos", "", "R/D = aplicaciones nominales RATE_BASED/DIRECT. G/NC/OR = máximos de intentos globales/no limpiables/grupos de una habilidad, sin sumar habilidades. Potenciación = puntos disponibles Base/Max; `cond.` significa candidato potencial sin magnitud disponible certificada. `—` significa ausencia de esa capacidad nominal, no banda Minor.", "", "| Ninja | Rol | R/D | G/NC/OR | Nominal propio máximo | Nature del testigo | Boost Base / Max |", "|---|---|---:|---:|---:|---|---:|"]
    for row in sorted(stages["MAX"],key=lambda r:r["entity"]["name"]):
        cc=best(row); a=cc["application"]; units=a["units"]
        modes=Counter(x["attempt"]["application"]["type"] for x in a["applications"])
        own=max((r["nominal_points"] for r in cc["own_rates"]),default=0)
        boost=[]
        for stage in stages:
            card=boost_maps[stage].get(row["entity"]["id"])
            boost.append(n(boost_points(card)) if card and boost_points(card)>0 else "cond." if card else "—")
        unit_counts="/".join(str(max((u[k] for u in units),default=0)) for k in ["global_attempts","persistent_global_attempts","choice_groups"])
        lines.append(f"| {row['entity']['name']} | {a['role']} | {modes['RATE_BASED']}/{modes['DIRECT']} | {unit_counts} | {n(own) if own else '—'} | {cc['source_nature'] if own else '—'} | {' / '.join(boost)} |")
    coverage = {r["entity"]["id"]:r["eligible_recipients"] for r in data.get("boost_coverage",[]) if r["stage"]=="MAX"}
    lines += ["", "## Potenciadores MAX y contexto real elegido", "", "La pareja es una hipótesis controlable de selección, no un miembro asumido de la formación. Las restricciones identitarias, de Nature aliada, de naturaleza enemiga y temporales permanecen separadas. No se interpreta un selector HIGHEST como global. Cobertura = otros aplicadores con al menos una build potencial compatible; disponibles = subconjunto con puntos positivos listos, sin enemigo supuesto. No son probabilidades ni tamaño de una formación.", "", "| Fuente | Puntos antes de skill | Receptor | Nature | Stage receptor | Cobertura / disponibles | Evidencia pertinente |", "|---|---:|---|---|---|---:|---|"]
    for card in sorted(boosts["MAX"],key=lambda c:c["entity"]["name"]):
        cc=next(w["cc"] for w in card["witnesses"] if w["cc"]["boost_present"])
        b=cc["boost"]; evidence=[]
        for c in b["contributions"]:
            if c["compatibility"] in ["INCOMPATIBLE","DIRECT_ONLY"]:continue
            a=c["atom"]
            evidence.append(f"{c['compatibility']}: {a.get('value','?')} {a['signal'].get('stat_id','')} → {target(a['recipients']['selector'])}; {a['availability']['level']}")
        for e in cc.get("documented_boosts",[]):
            evidence.append(f"POTENTIAL, documentación normalizada: −{n(e['points'])} {e['stat_id']} → {target(e['target'])}; desempate {e['tie_policy']}; `{e['source_locator']}`")
        recipients=coverage.get(card["entity"]["id"],[])
        lines.append(f"| {card['entity']['name']} | {n(cc.get('boost_points') or 0)} | {b['paired_dealer']['name']} | {b['nature']} | {cc.get('receiver_stage','—')} | {len(recipients)} / {sum(bool(r['ready_natures']) for r in recipients)} | {'<br>'.join(evidence)} |")
    lines += ["", "## Las 93 aplicaciones nominales MAX", "", "Tabla extraída de los efectos consultados. La columna nominal usa una única Nature propia compatible por fuente. DIRECT carece de tasa numérica. AND implica comprobaciones independientes; OR se identifica por grupo y solo elige una rama por uso; distintos grupos son independientes. Las condiciones y fuentes completas, procs y propiedades de fuente están en la entrada JSON; no se reemplazan por la auditoría previa.", "", "| Ninja / habilidad | CC | Limpieza | Modalidad / tasa nominal | Objetivos | Duración | Variante | AND / OR / proc |", "|---|---|---|---|---|---:|---|---|"]
    for row in sorted(stages["MAX"],key=lambda r:r["entity"]["name"]):
        cc=best(row)
        rates={(r['effect_id'],r['action_index']):r for r in cc['own_rates']}
        for a in cc["application"]["applications"]:
            p=a['atom']['provenance']; rate=rates.get((p['effect_id'],p['action_index'])); mode=a['attempt']['application']['type']
            rate_text=f"{mode}: {n(rate['base_points'])}+{n(rate['own_points'])}={n(rate['nominal_points'])}" if rate else mode
            choice=a['attempt'].get('choice'); relationship=f"OR `{choice['group_id']}` / {choice['alternative_id']}" if choice else 'Independiente'
            proc=a['atom']['availability'].get('chance')
            if proc is not None:relationship+=f"; proc {n(proc)}% {a['atom']['availability'].get('chance_scope','UNKNOWN')}"
            lines.append(f"| {row['entity']['name']} / {a.get('ability_name') or 'publicada'} | {a['status_name']} | {a['removal_policy']} | {rate_text} | {target(a['target'])} | {a['duration_rounds']} | {a['attempt']['variant']} | {relationship} |")
    lines += ["", "## Incertidumbres conservadas", "", "Los desempates HP UNKNOWN, variantes PUBLISHED_UNSPECIFIED y condiciones no resueltas permanecen en los descriptores del motor. No bloquean la existencia nominal de la capacidad. No se calcula probabilidad final, ni se presupone un set rival, una fórmula final de velocidad o una formación equipada. Las naturalezas controlables no se penalizan como naturaleza enemiga.", "", "La clasificación y cualquier promoción de bandas se revisan en `2026-10-09-mechanical-cc-componentes-calibracion.md`; este informe no ejecuta esa propuesta.", ""]
    report.write_text("\n".join(lines),encoding="utf-8")
    print(f"Written {report}")


if __name__ == "__main__":
    main()
