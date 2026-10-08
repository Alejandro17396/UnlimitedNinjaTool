# Mechanical Impact — poblaciones reales y bandas de revisión

2026-10-07. Modelo `ninja-mechanical-discovery-v1`, checkpoint B1/B2 `8f611c9`.
Entrega en revisión; no migración definitiva ni tuning por Ninja. Universo: 81 emisores Ninja activos.

## Definición y política estadística

Referencia MAX por receptor/métrica: cada emisor aporta su mejor valor general en un contexto propio controlable compatible. Son máximos **independientes de referencia**, no witnesses conjuntos para una query AND. La query evalúa cada contexto completo contra estas referencias. Allies usa exclusivamente receptores reales compatibles, sin su kit y sin el emisor.

Se conservan todos los ceros/débitos en las 81 filas, `all_values`, mediana y percentiles globales. La mediana de magnitud y ECDF se calculan sobre contribuyentes positivos: incluir ceros en esa mediana haría indefinida la ratio de numerosas capas. Prevalencia y templates conservan denominador81. Esta elección es explícita; no se presenta una mediana positiva como mediana de todo el catálogo.

Se reutiliza la matemática configurable de normalización, **no las poblaciones, bandas, perfiles ni lifts legacy**. Parámetros sin cambios ni tuning: percentiles `[.35,.60,.80,.93]`, ratios `[.75,1,1.25,1.6]`; High exige ratio estrictamente >1; shrinkage n0=3; template modal≥.60, prevalencia universal≥.80; rare≤3; fence Tukey1.5, unlock Exceptional solo para outlier certificado. Para templates se normaliza únicamente el exceso. Tanking/Damage toman la mejor capa; no lift por breadth, HP, RID o número de componentes.

JSON adjunto conserva las 81 filas de cada población, normalizaciones, ratios, percentiles, templates y conteos. Las columnas Moderate/High siguientes son el **mínimo observado entre las filas MAX que pasan**, no nuevos thresholds absolutos para otros valores o etapas.

## Poblaciones

| Lado | Métrica | Positivos /81 | Ceros/débitos | Mediana todos | Mediana positivos | Template | None positivo por template | Moderate observado | High observado |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Self Only | Defensive DR/AIR | 81 | 0 | 85 | 85 | 85 | 41 | 105 | 110 |
| Self Only | Offensive DR/AIR | 81 | 0 | 100 | 100 | 100 | 42 | 110 | 115 |
| Self Only | Defensive Final Damage | 18 | 63 | 0 | 30 | — | 0 | 30 | 35 |
| Self Only | Offensive Final Damage | 27 | 54 | 0 | 30 | — | 0 | 30 | 40 |
| Self Only | Anti Control | 60 | 21 | 50 | 55 | — | 0 | 55 | 60 |
| Self Only | Defense Physical | 25 | 56 | 0 | 40 | — | 0 | 35 | 50 |
| Self Only | Defense Strategy | 25 | 56 | 0 | 40 | — | 0 | 35 | 50 |
| Self Only | Enemy Attack | 46 | 35 | 20 | 30 | — | 0 | 30 | 35 |
| Self Only | Attack | 65 | 16 | 30 | 30 | 30 | 55 | 40 | 45 |
| Self Only | Enemy Defense Physical | 15 | 66 | 0 | 30 | — | 0 | 30 | 35 |
| Self Only | Enemy Defense Strategy | 15 | 66 | 0 | 30 | — | 0 | 30 | 35 |
| Allies | Defensive DR/AIR | 45 | 36 | 20 | 30 | — | 0 | 35 | 40 |
| Allies | Offensive DR/AIR | 50 | 31 | 30 | 30 | — | 0 | 35 | 40 |
| Allies | Defensive Final Damage | 21 | 60 | 0 | 30 | — | 0 | 30 | 35 |
| Allies | Offensive Final Damage | 27 | 54 | 0 | 30 | — | 0 | 30 | 40 |
| Allies | Anti Control | 30 | 51 | 0 | 25 | — | 0 | 25 | 30 |
| Allies | Defense Physical | 21 | 60 | 0 | 40 | — | 0 | 40 | 50 |
| Allies | Defense Strategy | 21 | 60 | 0 | 40 | — | 0 | 40 | 50 |
| Allies | Enemy Attack | 46 | 35 | 20 | 30 | — | 0 | 30 | 35 |
| Allies | Attack | 67 | 14 | 30 | 30 | 30 | 61 | 35 | 50 |
| Allies | Enemy Defense Physical | 15 | 66 | 0 | 30 | — | 0 | 30 | 35 |
| Allies | Enemy Defense Strategy | 15 | 66 | 0 | 30 | — | 0 | 30 | 35 |

## Conteos de queries

MAX, roleAll, rivalGeneral, sin filtro de capa. Moderate+/High+ son exclusivamente bandas mecánicas.

| Perfil | Impact | Moderate+ | High+ |
|---|---|---:|---:|
| Tanking | Any | 46 | 25 |
| Tanking | Self Only | 44 | 23 |
| Tanking | Allies | 45 | 25 |
| Tanking | Self And Allies | 43 | 23 |
| Damage | Any | 48 | 25 |
| Damage | Self Only | 41 | 15 |
| Damage | Allies | 45 | 23 |
| Damage | Self And Allies | 38 | 13 |
| Anti Control | Any | 52 | 19 |
| Anti Control | Self Only | 38 | 17 |
| Anti Control | Allies | 27 | 4 |
| Anti Control | Self And Allies | 13 | 2 |

## None / baseline

No se cambia silenciosamente la regla de template. None no es un nombre adecuado para describir ausencia mecánica en todas las filas: Self DR/AIR tiene41 contribuciones positivas en/bajo baseline85; Self DR ofensivo42 bajo100; ATK Self55 y Allies61 bajo30. Son **199 filas fuente/métrica** (con solapamiento entre Ninjas), no199 entidades. La UI distingue baseline/unbanded, población pequeña y ausencia de contribución general positiva. No se convierte baseline en Moderate. Esta política sigue siendo un punto a revisar antes de una migración definitiva.

## Acceptance cases

Bandas máximas por perfil/lado del kit: estas columnas son evaluaciones independientes; no prometen una conjunción entre máximos. La query AND conserva su witness completo.

| Ninja | Tanking Self (capa) | Tanking Allies (capa) | CC Self nominal / banda | CC Allies nominal / banda |
|---|---|---|---|---|
| Shodai Hokage | Exceptional (DR/AIR) | Exceptional (DR/AIR) | 70 / High | 15 / Minor |
| Uchiha Madara (Moon's Eye) | Very High (Final Damage) | Very High (Final Damage) | 70 / High | 25 / Moderate |
| Orochimaru (Akatsuki) | Very High (Final Damage) | Very High (Final Damage) | 25 / Minor | 25 / Moderate |
| Awakened Mitsuki | Very High (DR/AIR) | Very High (DR/AIR) | 55 / Moderate | 25 / Moderate |
| Sakon Ukon | Very High (DR/AIR) | Exceptional (DR/AIR) | 0 / None | 0 / None |
| Utakata | Very High (Attack Defense) | High (Attack Defense) | 30 / Minor | 30 / High |
| Jugo Sage | Moderate (Attack Defense) | Moderate (Final Damage) | 60 / High | 0 / None |
| Hyūga Neji | High (DR/AIR) | High (DR/AIR) | 30 / Minor | 30 / High |
| Otsutsuki Jigen | Moderate (Attack Defense) | Moderate (Attack Defense) | 80 / Very High | 25 / Moderate |
| Kakashi (Kamui) | High (DR/AIR) | High (DR/AIR) | 80 / Very High | 35 / Very High |
| Karin (Guyver) | Minor (DR/AIR) | High (DR/AIR) | 55 / Moderate | 0 / None |

Tanking + Anti-Control / High / Any: 9 matches. Hashirama-Madara, Hinata (Soccer Star), 5-tail Han, Hyūga Neji, Kakashi (Kamui), Shodai Hokage, Uchiha Madara (Moon's Eye), Utakata, Uzumaki Boruto. Jugo queda fuera por mitigación, no por un ajuste nominal.

## Resultados y anomalías explícitas

- Shodai: Self140=70+40+30, Allies70=40+30 en DR/AIR; Exceptional en esta capa. Final Damage separado.
- Madara: SelfCC70=45+25 con Fire/Earth/Thunder, High; Allies25 Moderate. No70 incondicional.
- Orochimaru: DEF50 y Enemy ATK−35 general, dos mecanismos; FDR40 Very High y RID20 fuera de bandas. Nunca85.
- Mitsuki: Enemy ATK floor30, matchup40 Supporter; DR/AIR125 y FDR35 reales. La partición deriva de selectors.
- Sakon: EnemyATK floor0/matchup50 Fire y CC floor0/matchup30 Wind; alternativas incompatibles. Su Tanking general procede de otras capas válidas.
- Utakata: CC30 Water en Self y Allies; Minor vs High por referencias distintas. DEF Self90 compatible y Ally50 son reales: el vector no domina universalmente al de Orochimaru porque falta supresión general de ATK.
- Jugo: HP140 separado; SelfFDR0, AllyFDR30 compatible por role; Tanking Moderate, SelfCC60 High. No Tanking High ni AND High por HP.
- Neji: reducción universal EnemyControlRate−30 certifica CC30 para ambos lados. SelfMinor / AlliesHigh; descubrible con Any/Allies, no forzado a High en Self.
- Jigen: HP105 separado; SelfCC80 compatible Very High. HP no salva TankingModerate.
- Kamui: SelfCC80 Very High; Support ally35 Very High, Assaulter25 Moderate; receptor concreto, sin su kit.
- Karin: HP85=60+50−25; AIR100=75+40−15. SelfTankingMinor en esta referencia, AllyHigh; se conservan débitos.

## Reproducción

`cargo test -p application --test mechanical_discovery --offline` escribe `target/mechanical-validation.json`. Después `python tools/report-mechanical-impact.py` regenera este Markdown y su JSON versionado. No edita catálogo ni configuración estadística.
