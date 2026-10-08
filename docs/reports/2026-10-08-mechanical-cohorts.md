# Mechanical Impact — referencias por periodo

2026-10-08. Checkpoint B1/B2 `8f611c9`; nueva entrega sin commit, pendiente de prueba manual.
Modelo `ninja-mechanical-discovery-v2`. No hay tuning ni incorporación de growth.

La fecha filtra emisores. Full catalogue conserva la referencia de81 Ninjas; Selected period reconstruye las22 poblaciones MAX usando únicamente los emisores del intervalo inclusivo año/mes. Self y Allies permanecen separados. Los receptores compatibles siguen perteneciendo al catálogo completo y no aportan su kit.

Las métricas nominales y envelopes originales se conservan: cambian exclusivamente referencias/normalizaciones/bandas. Role sigue siendo un filtro de salida. Base/Current usan MAX del periodo, sin reconstruir por etapa/role. Fechas incompletas no se infieren; se excluyen del periodo y se informa su número. Los81 Ninjas actuales tienen fecha completa.

Ceros/débitos permanecen en todas las filas. Mediana de ratios/ECDF sobre positivos; templates/prevalencia con denominador de la cohorte. Parámetros de normalización idénticos a la entrega anterior. Moderate/High observados son el menor valor MAX que pasa, no nuevos thresholds absolutos.

La UI envía el mes actual como límite superior; estos escenarios de validación usan2026-10 explícitamente para ser reproducibles. All time elimina el intervalo y restaura Full catalogue.

## 2023-12 a 2026-10

Referencia: **34 Ninjas**. Fechas desconocidas excluidas: 0.

| Lado | Métrica | Positivos / referencia | Mediana todos | Mediana positivos | Template | None por template | Moderate observado | High observado |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| Self Only | Defensive DR/AIR | 34 / 34 | 90 | 90 | 90 | 17 | 105 | 110 |
| Self Only | Offensive DR/AIR | 34 / 34 | 105 | 105 | 105 | 24 | 120 | 120 |
| Self Only | Defensive Final Damage | 9 / 34 | 0 | 35 | — | 0 | 35 | 40 |
| Self Only | Offensive Final Damage | 17 / 34 | 10 | 30 | — | 0 | 30 | — |
| Self Only | Anti Control | 27 / 34 | 55 | 55 | — | 0 | 55 | 70 |
| Self Only | Defense Physical | 8 / 34 | 0 | 35 | — | 0 | 30 | 50 |
| Self Only | Defense Strategy | 8 / 34 | 0 | 35 | — | 0 | 30 | 50 |
| Self Only | Enemy Attack | 27 / 34 | 30 | 30 | — | 0 | 30 | 35 |
| Self Only | Attack | 34 / 34 | 30 | 30 | 30 | 29 | 40 | 45 |
| Self Only | Enemy Defense Physical | 10 / 34 | 0 | 30 | — | 0 | 30 | 35 |
| Self Only | Enemy Defense Strategy | 10 / 34 | 0 | 30 | — | 0 | 30 | 35 |
| Allies | Defensive DR/AIR | 20 / 34 | 20 | 30 | — | 0 | 30 | 40 |
| Allies | Offensive DR/AIR | 27 / 34 | 30 | 30 | — | 0 | 30 | 35 |
| Allies | Defensive Final Damage | 11 / 34 | 0 | 30 | — | 0 | 30 | 40 |
| Allies | Offensive Final Damage | 17 / 34 | 10 | 30 | — | 0 | 30 | — |
| Allies | Anti Control | 19 / 34 | 25 | 25 | — | 0 | 25 | 35 |
| Allies | Defense Physical | 8 / 34 | 0 | 32.5 | — | 0 | 30 | 40 |
| Allies | Defense Strategy | 8 / 34 | 0 | 32.5 | — | 0 | 30 | 40 |
| Allies | Enemy Attack | 27 / 34 | 30 | 30 | — | 0 | 30 | 35 |
| Allies | Attack | 34 / 34 | 30 | 30 | 30 | 31 | 35 | — |
| Allies | Enemy Defense Physical | 10 / 34 | 0 | 30 | — | 0 | 30 | 35 |
| Allies | Enemy Defense Strategy | 10 / 34 | 0 | 30 | — | 0 | 30 | 35 |

| Perfil | Impact | Moderate+ | High+ |
|---|---|---:|---:|
| Tanking | Any | 22 | 10 |
| Tanking | Self Only | 20 | 9 |
| Tanking | Allies | 22 | 10 |
| Tanking | Self And Allies | 20 | 9 |
| Damage | Any | 28 | 11 |
| Damage | Self Only | 20 | 7 |
| Damage | Allies | 28 | 9 |
| Damage | Self And Allies | 20 | 5 |
| Anti Control | Any | 27 | 11 |
| Anti Control | Self Only | 21 | 11 |
| Anti Control | Allies | 19 | 2 |
| Anti Control | Self And Allies | 13 | 2 |

Las bandas relativas pueden bajar, subir o quedar unbanded al cambiar templates o tamaño de muestra. No garantizan más resultados recientes ni incorporan la calidad de atributos base.

## 2025-01 a 2026-10

Referencia: **21 Ninjas**. Fechas desconocidas excluidas: 0.

| Lado | Métrica | Positivos / referencia | Mediana todos | Mediana positivos | Template | None por template | Moderate observado | High observado |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| Self Only | Defensive DR/AIR | 21 / 21 | 95 | 95 | 95 | 11 | 105 | 115 |
| Self Only | Offensive DR/AIR | 21 / 21 | 105 | 105 | 105 | 15 | 110 | 120 |
| Self Only | Defensive Final Damage | 7 / 21 | 0 | 35 | — | 0 | 30 | 40 |
| Self Only | Offensive Final Damage | 12 / 21 | 20 | 27.5 | — | 0 | 25 | 30 |
| Self Only | Anti Control | 18 / 21 | 55 | 55 | 55 | 10 | 80 | — |
| Self Only | Defense Physical | 6 / 21 | 0 | 30 | — | 0 | 30 | 40 |
| Self Only | Defense Strategy | 6 / 21 | 0 | 30 | — | 0 | 30 | 40 |
| Self Only | Enemy Attack | 18 / 21 | 30 | 30 | 30 | 16 | 35 | — |
| Self Only | Attack | 21 / 21 | 30 | 30 | 30 | 18 | 35 | 40 |
| Self Only | Enemy Defense Physical | 9 / 21 | 0 | 30 | — | 0 | 30 | 35 |
| Self Only | Enemy Defense Strategy | 9 / 21 | 0 | 30 | — | 0 | 30 | 35 |
| Allies | Defensive DR/AIR | 15 / 21 | 30 | 30 | — | 0 | 30 | 40 |
| Allies | Offensive DR/AIR | 17 / 21 | 30 | 30 | 30 | 12 | 35 | 45 |
| Allies | Defensive Final Damage | 8 / 21 | 0 | 32.5 | — | 0 | 30 | 40 |
| Allies | Offensive Final Damage | 12 / 21 | 20 | 27.5 | — | 0 | 25 | 30 |
| Allies | Anti Control | 13 / 21 | 25 | 25 | — | 0 | 25 | 35 |
| Allies | Defense Physical | 6 / 21 | 0 | 30 | — | 0 | 30 | 40 |
| Allies | Defense Strategy | 6 / 21 | 0 | 30 | — | 0 | 30 | 40 |
| Allies | Enemy Attack | 18 / 21 | 30 | 30 | 30 | 16 | 35 | — |
| Allies | Attack | 21 / 21 | 30 | 30 | 30 | 19 | 35 | — |
| Allies | Enemy Defense Physical | 9 / 21 | 0 | 30 | — | 0 | 30 | 35 |
| Allies | Enemy Defense Strategy | 9 / 21 | 0 | 30 | — | 0 | 30 | 35 |

| Perfil | Impact | Moderate+ | High+ |
|---|---|---:|---:|
| Tanking | Any | 12 | 7 |
| Tanking | Self Only | 11 | 6 |
| Tanking | Allies | 12 | 7 |
| Tanking | Self And Allies | 11 | 6 |
| Damage | Any | 15 | 9 |
| Damage | Self Only | 15 | 9 |
| Damage | Allies | 15 | 9 |
| Damage | Self And Allies | 15 | 9 |
| Anti Control | Any | 13 | 2 |
| Anti Control | Self Only | 7 | 0 |
| Anti Control | Allies | 13 | 2 |
| Anti Control | Self And Allies | 7 | 0 |

Las bandas relativas pueden bajar, subir o quedar unbanded al cambiar templates o tamaño de muestra. No garantizan más resultados recientes ni incorporan la calidad de atributos base.

## 2026-01 a 2026-10

Referencia: **9 Ninjas**. Fechas desconocidas excluidas: 0.

| Lado | Métrica | Positivos / referencia | Mediana todos | Mediana positivos | Template | None por template | Moderate observado | High observado |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| Self Only | Defensive DR/AIR | 9 / 9 | 95 | 95 | 95 | 5 | 115 | 125 |
| Self Only | Offensive DR/AIR | 9 / 9 | 105 | 105 | 105 | 5 | 110 | 160 |
| Self Only | Defensive Final Damage | 3 / 9 | 0 | 40 | — | 0 | — | — |
| Self Only | Offensive Final Damage | 7 / 9 | 25 | 25 | — | 0 | 25 | 30 |
| Self Only | Anti Control | 7 / 9 | 55 | 70 | — | 0 | 55 | 80 |
| Self Only | Defense Physical | 5 / 9 | 20 | 30 | — | 0 | 30 | 50 |
| Self Only | Defense Strategy | 5 / 9 | 20 | 30 | — | 0 | 30 | 50 |
| Self Only | Enemy Attack | 8 / 9 | 30 | 30 | 30 | 6 | 35 | — |
| Self Only | Attack | 9 / 9 | 30 | 30 | 30 | 7 | 35 | 40 |
| Self Only | Enemy Defense Physical | 4 / 9 | 0 | 35 | — | 0 | 35 | 40 |
| Self Only | Enemy Defense Strategy | 4 / 9 | 0 | 35 | — | 0 | 35 | 40 |
| Allies | Defensive DR/AIR | 6 / 9 | 20 | 35 | — | 0 | 30 | 40 |
| Allies | Offensive DR/AIR | 7 / 9 | 30 | 30 | — | 0 | 30 | 35 |
| Allies | Defensive Final Damage | 4 / 9 | 0 | 35 | — | 0 | 30 | 40 |
| Allies | Offensive Final Damage | 7 / 9 | 25 | 25 | — | 0 | 25 | 30 |
| Allies | Anti Control | 5 / 9 | 25 | 25 | — | 0 | 25 | 35 |
| Allies | Defense Physical | 5 / 9 | 20 | 30 | — | 0 | 30 | 50 |
| Allies | Defense Strategy | 5 / 9 | 20 | 30 | — | 0 | 30 | 50 |
| Allies | Enemy Attack | 8 / 9 | 30 | 30 | 30 | 6 | 35 | — |
| Allies | Attack | 9 / 9 | 30 | 30 | 30 | 8 | 35 | — |
| Allies | Enemy Defense Physical | 4 / 9 | 0 | 35 | — | 0 | 35 | 40 |
| Allies | Enemy Defense Strategy | 4 / 9 | 0 | 35 | — | 0 | 35 | 40 |

| Perfil | Impact | Moderate+ | High+ |
|---|---|---:|---:|
| Tanking | Any | 5 | 4 |
| Tanking | Self Only | 5 | 2 |
| Tanking | Allies | 5 | 4 |
| Tanking | Self And Allies | 5 | 2 |
| Damage | Any | 8 | 5 |
| Damage | Self Only | 7 | 4 |
| Damage | Allies | 8 | 4 |
| Damage | Self And Allies | 7 | 3 |
| Anti Control | Any | 7 | 3 |
| Anti Control | Self Only | 6 | 3 |
| Anti Control | Allies | 5 | 1 |
| Anti Control | Self And Allies | 4 | 1 |

Las bandas relativas pueden bajar, subir o quedar unbanded al cambiar templates o tamaño de muestra. No garantizan más resultados recientes ni incorporan la calidad de atributos base.

## Reproducción

`cargo test -p application --test mechanical_discovery --offline` y después `python tools/report-mechanical-cohorts.py`. El JSON adjunto conserva todas las filas, percentiles, ratios, estados/templates y conteos. La caché de referencias admite cuatro intervalos por identidad de catálogo; los envelopes se comparten mediante Arc y no se recalculan para cada benchmark.
