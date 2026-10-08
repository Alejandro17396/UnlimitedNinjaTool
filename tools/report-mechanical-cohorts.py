"""Render dated references from the real-catalogue mechanical_discovery Rust test."""
import json
from pathlib import Path

root = Path(__file__).resolve().parents[1]
data = json.loads((root / "target/mechanical-cohort-validation.json").read_text(encoding="utf-8"))
stem = "2026-10-08-mechanical-cohorts"
out = root / "docs/reports"
bands = ["NONE", "MINOR", "MODERATE", "HIGH", "VERY_HIGH", "EXCEPTIONAL"]


def label(value):
    return value.replace("_", " ").title().replace("Dr Air", "DR/AIR")


def observed(population, band):
    values = [r["value"] for r in population["rows"] if bands.index(r["band"]) >= bands.index(band)]
    return f"{min(values):g}" if values else "—"


lines = [
    "# Mechanical Impact — referencias por periodo", "",
    "2026-10-08. Checkpoint B1/B2 `8f611c9`; nueva entrega sin commit, pendiente de prueba manual.",
    f"Modelo `{data['model']}`. No hay tuning ni incorporación de growth.", "",
    "La fecha filtra emisores. Full catalogue conserva la referencia de81 Ninjas; Selected period reconstruye las22 poblaciones MAX usando únicamente los emisores del intervalo inclusivo año/mes. Self y Allies permanecen separados. Los receptores compatibles siguen perteneciendo al catálogo completo y no aportan su kit.", "",
    "Las métricas nominales y envelopes originales se conservan: cambian exclusivamente referencias/normalizaciones/bandas. Role sigue siendo un filtro de salida. Base/Current usan MAX del periodo, sin reconstruir por etapa/role. Fechas incompletas no se infieren; se excluyen del periodo y se informa su número. Los81 Ninjas actuales tienen fecha completa.", "",
    "Ceros/débitos permanecen en todas las filas. Mediana de ratios/ECDF sobre positivos; templates/prevalencia con denominador de la cohorte. Parámetros de normalización idénticos a la entrega anterior. Moderate/High observados son el menor valor MAX que pasa, no nuevos thresholds absolutos.", "",
    "La UI envía el mes actual como límite superior; estos escenarios de validación usan2026-10 explícitamente para ser reproducibles. All time elimina el intervalo y restaura Full catalogue.", "",
]
for cohort in data["cohorts"]:
    p = cohort["period"]
    title = f"{p['from']['year']}-{p['from']['month']:02d} a {p['through']['year']}-{p['through']['month']:02d}"
    lines += [f"## {title}", "", f"Referencia: **{cohort['scope']['reference_ninjas']} Ninjas**. Fechas desconocidas excluidas: {cohort['scope']['unknown_dates_excluded']}.", "",
              "| Lado | Métrica | Positivos / referencia | Mediana todos | Mediana positivos | Template | None por template | Moderate observado | High observado |",
              "|---|---|---:|---:|---:|---:|---:|---:|---:|"]
    for pop in cohort["populations"]:
        stats = pop["stats"]
        template = stats.get("template")
        baseline = f"{template['baseline']:g}" if template else "—"
        lines.append(f"| {label(pop['side'])} | {label(pop['metric'])} | {stats['n']} / {stats['universe']} | {pop['all_median']:g} | {stats['median']:g} | {baseline} | {pop['template_none_positive']} | {observed(pop,'MODERATE')} | {observed(pop,'HIGH')} |")
    lines += ["", "| Perfil | Impact | Moderate+ | High+ |", "|---|---|---:|---:|"]
    grouped = {}
    for c in cohort["counts"]:
        grouped.setdefault((c["profile"], c["impact"]), {})[c["minimum"]] = c["count"]
    for (profile, impact), counts in grouped.items():
        lines.append(f"| {label(profile)} | {label(impact)} | {counts['MODERATE']} | {counts['HIGH']} |")
    lines += ["", "Las bandas relativas pueden bajar, subir o quedar unbanded al cambiar templates o tamaño de muestra. No garantizan más resultados recientes ni incorporan la calidad de atributos base.", ""]
lines += ["## Reproducción", "", "`cargo test -p application --test mechanical_discovery --offline` y después `python tools/report-mechanical-cohorts.py`. El JSON adjunto conserva todas las filas, percentiles, ratios, estados/templates y conteos. La caché de referencias admite cuatro intervalos por identidad de catálogo; los envelopes se comparten mediante Arc y no se recalculan para cada benchmark.", ""]
(out / f"{stem}.md").write_text("\n".join(lines), encoding="utf-8")
(out / f"{stem}.json").write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
print(out / f"{stem}.md")
