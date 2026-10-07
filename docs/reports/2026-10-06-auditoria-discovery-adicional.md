# Ampliación de auditoría — Guided Discovery, HP y Anti-Control

6 de octubre de 2026. **Solo diagnóstico.** No se modifica código de producto, catálogo, scoring, thresholds ni UI. Las alternativas de este informe son escenarios, no decisiones adoptadas.

## Alcance, fuente y reproducibilidad

Se ejecutan las APIs reales `DiscoveryIndex::discover` y `StrategicIndex::evaluate` del commit `087135d`, con el paquete `2026.10.06-catalogue-fixes`: 81 ninjas, 55 equipos, 49 accesorios. Los 185 documentos coinciden con la copia preservada del catálogo de revisión 9 (`C:/IA/strategic-profiles-analysis/work/rev9-source.sqlite`) tras normalizar únicamente opcionales vacíos y `include_self:false` por defecto. También coincide el vocabulario de stats/mecánicas, normalizando orden del registro y cabecera de envelope. La comparación se hace con SQLite `mode=ro` y `query_only=ON`. El índice del paquete anuncia revisión 0 porque no carga una base instalada; no significa catálogo histórico ni revisión de usuario 0.

No se reproduce una formación concreta ni se inspecciona la sesión abierta. Se reproduce la consulta de la aplicación sobre el contenido contrastado con revisión 9. Los benchmarks Ninja son independientes de Equipment/Accessories. MAX resuelve ADD/REPLACE/REMOVE; no suma versiones de un despertar reemplazado.

Un ejecutable diagnóstico aislado en `target/strategic-audit-run/` llama al código actual sin editarlo. Exporta las 12 combinaciones de tier y lente por ninja, las poblaciones y escenarios. Los cálculos de normalización de totales y de rol usan también `engine::strategic::normalize`, sin implantar poblaciones nuevas en la aplicación.

Evidencia consultable: [datos y trazas](2026-10-06-auditoria-discovery-adicional.json). La traza conserva valores, estadísticas, variantes, selectores, textos y procedencia de efectos; los objetos repetidos se guardan una vez en `registries`, y `$ref: categoría/id` apunta a ellos. `target/strategic-audit-run/raw.json` contiene además el volcado íntegro sin reducir.

## Reglas exactas que explican las bandas

Una población se separa por kind, unidad, eje, familia de stat, operación, scope y disponibilidad. El rol del **proveedor** no divide poblaciones. Nature/role/gender/combat type del **destinatario** se agrupan como CATEGORY; character/group/main como IDENTITY. Sus valores concretos permanecen en el selector, pero no forman una población por Fire o por Support destinatario.

Atoms estáticos con la misma stat, selector exacto y unidad se suman; distintos selectores o unidades son variantes alternativas y se toma la mayor. Physical/Strategy Defense comparten familia DEF, no suman dos veces. Cada eje elige su mejor contribución normalizada. El perfil toma el eje pico; cuatro ejes core High+ elevan una banda, como máximo hasta Exceptional. Inmunidades, counters y rare capabilities no elevan esa banda. Las penalizaciones se muestran separadas; no se restan del pico.

Normalización: mid-rank ECDF; shrinkage n0=3; percentiles Moderate/High/Very High/Exceptional = 35/60/80/93%; ratios = 0.75/1/1.25/1.6. High exige ratio estrictamente >1. Banda = mínimo de ambos guards, salvo unlock de outlier Tukey cuando percentile ya es Exceptional. n≤3 da rare capability sin banda. Una plantilla de moda ≥60% del universo o prevalencia ≥80% puntúa solo su exceso; percentile pasa a referirse a los excedentes. No se cambian estas reglas.

Las tablas distinguen **p bruto** de **p usado** tras template/shrinkage. Ratio siempre usa valor registrado / mediana registrada. Una stat con banda — puede tener valor real: no significa ausencia de efecto.

## HP dentro de Tanking

El modelo actual declara Tanking como mitigación **y** supervivencia. HP es un eje core con el mismo derecho a dominar el perfil que DEF/AIR/FDR. No comprueba que exista mitigación suficiente antes de admitir un pico HP. El HP efectivo no tiene banda de producción y no participa en ese pico.

La distinción propuesta tiene fundamento: el pool HP no está en la fórmula de daño directo documentada en el análisis original (§3.1). Modifica cuánto daño se puede sobrevivir, no el importe de cada golpe. Puede tener valor con mitigación alta, curación o condiciones finales, pero este scorer no calcula daño entrante, turnos de supervivencia ni condición de victoria. También conserva shields como capacidades raras: la ausencia de banda DEF no certifica ausencia de protección mecánica.

Hay **22** casos con pico HP: 20 High, 2 Very High y 0 Exceptional. **16** pierden High+ al quitar HP; 6 lo conservan. Alcance principal: Ninja / MAX / Formation-aware / All. El apéndice JSON también permite revisar cada lente por separado.

### Lista completa y segundo eje defensivo

| Ninja | Tanking | HP pico / scope | n | Mediana | p bruto | p usado | Ratio | Band HP | Segundo eje | Sin HP |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Otsutsuki Jigen | Very High | 45 / TEAM | 64 | 35 | 97.66% | 95.52% | 1.28571 | Very High | Enemy Attack reduction Moderate | Moderate |
| Shodai Hokage | High | 40 / TEAM | 64 | 35 | 79.69% | 78.36% | 1.14286 | High | Avoid Injury High | High |
| Jugo Sage | High | 40 / TEAM | 64 | 35 | 79.69% | 78.36% | 1.14286 | High | Final Damage Reduction High | High |
| Boa Hancock | High | 50 / TEAM_QUALIFIED | 7 | 40 | 78.57% | 70.00% | 1.25 | High | Avoid Injury — | — |
| 7th hokage & shadow | High | 40 / TEAM | 64 | 35 | 79.69% | 78.36% | 1.14286 | High | Enemy Attack reduction Moderate | Moderate |
| Reanimated Hidan | High | 40 / TEAM | 64 | 35 | 79.69% | 78.36% | 1.14286 | High | Final Damage Reduction Minor | Minor |
| Uzumaki Boruto | High | 40 / TEAM | 64 | 35 | 79.69% | 78.36% | 1.14286 | High | Enemy Damage Rate reduction High | High |
| Warrior Sakura | High | 160 / SELF | 64 | 60 | 99.22% | 77.78% | 2.66667 | High | Final Damage Reduction High | High |
| Warlord Sakura | High | 50 / TEAM_QUALIFIED | 7 | 40 | 78.57% | 70.00% | 1.25 | High | Enemy Attack reduction Moderate | Moderate |
| 6th Mizukage Chojuro | High | 40 / TEAM | 64 | 35 | 79.69% | 78.36% | 1.14286 | High | Enemy Attack reduction Moderate | Moderate |
| Uzumaki Kushina (Summer) | High | 40 / TEAM | 64 | 35 | 79.69% | 78.36% | 1.14286 | High | Avoid Injury — | — |
| Human Path Pain | High | 40 / TEAM | 64 | 35 | 79.69% | 78.36% | 1.14286 | High | Enemy Attack reduction Minor | Minor |
| Kusanagi Kyo | High | 40 / TEAM | 64 | 35 | 79.69% | 78.36% | 1.14286 | High | Avoid Injury Moderate | Moderate |
| Hayate&Yugao | High | 40 / TEAM | 64 | 35 | 79.69% | 78.36% | 1.14286 | High | Avoid Injury Moderate | Moderate |
| Orochimaru from Boruto | High | 40 / TEAM | 64 | 35 | 79.69% | 78.36% | 1.14286 | High | Enemy Damage Rate reduction High | High |
| Indra&Ashura | High | 40 / TEAM | 64 | 35 | 79.69% | 78.36% | 1.14286 | High | Enemy Attack reduction Moderate | Moderate |
| Mitarashi Anko | High | 40 / TEAM | 64 | 35 | 79.69% | 78.36% | 1.14286 | High | Avoid Injury Moderate | Moderate |
| Uchiha Sarada | High | 40 / TEAM | 64 | 35 | 79.69% | 78.36% | 1.14286 | High | Enemy Attack reduction Moderate | Moderate |
| Karin (Guyver) | Very High | 50 / TEAM | 64 | 35 | 99.22% | 97.01% | 1.42857 | Very High | Avoid Injury High | High |
| Shikamaru Nara | High | 40 / TEAM | 64 | 35 | 79.69% | 78.36% | 1.14286 | High | Avoid Injury Moderate | Moderate |
| Might Gai (Gate of Death) | High | 40 / TEAM | 64 | 35 | 79.69% | 78.36% | 1.14286 | High | Avoid Injury Moderate | Moderate |
| Sasuke (Taka) | High | 40 / TEAM | 64 | 35 | 79.69% | 78.36% | 1.14286 | High | Enemy Attack reduction Moderate | Moderate |

### HP SELF, HP TEAM y effective Carrier HP separados

Cada celda de SELF/TEAM incluye `valor · n · mediana · p bruto / p usado · ratio · band`. TEAM(Q) significa TEAM_QUALIFIED[CATEGORY]/FORMATION; TEAM ordinario y SELF son STATIC. El total Carrier se calcula sumando partes simultáneas compatibles: no es una stat final del HUD ni una población SELF existente. La banda del total en esta tabla es **diagnóstica**, construyendo una población nueva de best totals de todos los ninjas, sin mezclarlos con SELF/TEAM.

| Ninja | HP SELF | HP TEAM | Effective Carrier HP: guaranteed → best; comparación diagnóstica |
| --- | --- | --- | --- |
| Otsutsuki Jigen | 60 · 64 · 60 · 46.88% / — · 1 · — | 45 · 64 · 35 · 97.66% / 95.52% · 1.28571 · Very High | 105 → 105; 105 · 76 · 90 · 87.50% / 70.27% · 1.16667 · High |
| Shodai Hokage | 60 · 64 · 60 · 46.88% / — · 1 · — | 40 · 64 · 35 · 79.69% / 78.36% · 1.14286 · High | 100 → 100; 100 · 76 · 90 · 75.66% / 45.95% · 1.11111 · Moderate |
| Jugo Sage | 100 · 64 · 60 · 94.53% / 44.44% · 1.66667 · Moderate | 40 · 64 · 35 · 79.69% / 78.36% · 1.14286 · High | 140 → 140; 140 · 76 · 90 · 95.39% / 86.49% · 1.55556 · Very High |
| Boa Hancock | — | TEAM(Q): 50 · 7 · 40 · 78.57% / 70.00% · 1.25 · High | 50 → 50; 50 · 76 · 90 · 15.79% / — · 0.555556 · — |
| 7th hokage & shadow | — | 40 · 64 · 35 · 79.69% / 78.36% · 1.14286 · High | 40 → 40; 40 · 76 · 90 · 12.50% / — · 0.444444 · — |
| Reanimated Hidan | 90 · 64 · 60 · 92.19% / 27.78% · 1.5 · Minor | 40 · 64 · 35 · 79.69% / 78.36% · 1.14286 · High | 130 → 130; 130 · 76 · 90 · 94.08% / 83.78% · 1.44444 · Very High |
| Uzumaki Boruto | — | 40 · 64 · 35 · 79.69% / 78.36% · 1.14286 · High | 40 → 40; 40 · 76 · 90 · 12.50% / — · 0.444444 · — |
| Warrior Sakura | 160 · 64 · 60 · 99.22% / 77.78% · 2.66667 · High | — | 160 → 160; 160 · 76 · 90 · 96.71% / 89.19% · 1.77778 · Very High |
| Warlord Sakura | 60 · 64 · 60 · 46.88% / — · 1 · — | TEAM(Q): 50 · 7 · 40 · 78.57% / 70.00% · 1.25 · High | 110 → 110; 110 · 76 · 90 · 90.13% / 75.68% · 1.22222 · High |
| 6th Mizukage Chojuro | 60 · 64 · 60 · 46.88% / — · 1 · — | 40 · 64 · 35 · 79.69% / 78.36% · 1.14286 · High | 100 → 100; 100 · 76 · 90 · 75.66% / 45.95% · 1.11111 · Moderate |
| Uzumaki Kushina (Summer) | 60 · 64 · 60 · 46.88% / — · 1 · — | 40 · 64 · 35 · 79.69% / 78.36% · 1.14286 · High | 100 → 100; 100 · 76 · 90 · 75.66% / 45.95% · 1.11111 · Moderate |
| Human Path Pain | 60 · 64 · 60 · 46.88% / — · 1 · — | 40 · 64 · 35 · 79.69% / 78.36% · 1.14286 · High | 100 → 100; 100 · 76 · 90 · 75.66% / 45.95% · 1.11111 · Moderate |
| Kusanagi Kyo | 60 · 64 · 60 · 46.88% / — · 1 · — | 40 · 64 · 35 · 79.69% / 78.36% · 1.14286 · High | 100 → 100; 100 · 76 · 90 · 75.66% / 45.95% · 1.11111 · Moderate |
| Hayate&Yugao | 60 · 64 · 60 · 46.88% / — · 1 · — | 40 · 64 · 35 · 79.69% / 78.36% · 1.14286 · High | 100 → 100; 100 · 76 · 90 · 75.66% / 45.95% · 1.11111 · Moderate |
| Orochimaru from Boruto | 60 · 64 · 60 · 46.88% / — · 1 · — | 40 · 64 · 35 · 79.69% / 78.36% · 1.14286 · High | 100 → 100; 100 · 76 · 90 · 75.66% / 45.95% · 1.11111 · Moderate |
| Indra&Ashura | 60 · 64 · 60 · 46.88% / — · 1 · — | 40 · 64 · 35 · 79.69% / 78.36% · 1.14286 · High | 100 → 100; 100 · 76 · 90 · 75.66% / 45.95% · 1.11111 · Moderate |
| Mitarashi Anko | 60 · 64 · 60 · 46.88% / — · 1 · — | 40 · 64 · 35 · 79.69% / 78.36% · 1.14286 · High | 100 → 100; 100 · 76 · 90 · 75.66% / 45.95% · 1.11111 · Moderate |
| Uchiha Sarada | 60 · 64 · 60 · 46.88% / — · 1 · — | 40 · 64 · 35 · 79.69% / 78.36% · 1.14286 · High | 100 → 100; 100 · 76 · 90 · 75.66% / 45.95% · 1.11111 · Moderate |
| Karin (Guyver) | 60 · 64 · 60 · 46.88% / — · 1 · — | 50 · 64 · 35 · 99.22% / 97.01% · 1.42857 · Very High | 85 → 85; 85 · 76 · 90 · 28.29% / — · 0.944444 · — |
| Shikamaru Nara | 60 · 64 · 60 · 46.88% / — · 1 · — | 40 · 64 · 35 · 79.69% / 78.36% · 1.14286 · High | 100 → 100; 100 · 76 · 90 · 75.66% / 45.95% · 1.11111 · Moderate |
| Might Gai (Gate of Death) | 60 · 64 · 60 · 46.88% / — · 1 · — | 40 · 64 · 35 · 79.69% / 78.36% · 1.14286 · High | 100 → 100; 100 · 76 · 90 · 75.66% / 45.95% · 1.11111 · Moderate |
| Sasuke (Taka) | 60 · 64 · 60 · 46.88% / — · 1 · — | 40 · 64 · 35 · 79.69% / 78.36% · 1.14286 · High | 100 → 100; 100 · 76 · 90 · 75.66% / 45.95% · 1.11111 · Moderate |

Población efectiva HP: n=76, mediana=90; template MEDIAN por prevalencia. No hay casos pico HP debidos al total Carrier: el total no interviene en scoring. El caso SELF pico es Warrior Sakura; el resto se domina desde auras TEAM. Otsutsuki Jigen alcanza Very High con TEAM +45 pese a que su segundo eje es Moderate. Karin alcanza Very High con TEAM +50 y segundo eje High. Su total propio es **85 = 60 SELF + 50 TEAM − 25 SELF**: Carrier sí incluye la penalización HP, mientras la banda del eje usa las contribuciones positivas separadas. No existe actualmente un pico HP Exceptional en esta consulta de Tanking individual.

### Escenarios HP, sin adoptar ninguno

Para que sean reproducibles se fija esta interpretación: **S1** limita la banda del eje HP a Moderate y recompone el perfil (HP deja de contar como eje High para breadth). **S2** conserva la banda original HP para contar breadth, pero impide que HP sea pico; sin otro eje positivo no genera perfil. **S3** elimina HP del pico y de breadth y muestra HP aparte como survivability, manteniendo sus poblaciones actuales. S3 separa únicamente HP; no pretende haber reclasificado todavía Sustain/Aid/shields. Se conservan las poblaciones originales de los demás ejes; no se recalibra el catálogo.

| Ninja | Actual | S1 cap HP | S2 supporting | S3 sin HP | Survivability HP aparte |
| --- | --- | --- | --- | --- | --- |
| Otsutsuki Jigen | Very High | Moderate | Moderate | Moderate | Very High |
| Shodai Hokage | High | High | High | High | High |
| Jugo Sage | High | High | High | High | High |
| Boa Hancock | High | Moderate | — | — | High |
| 7th hokage & shadow | High | Moderate | Moderate | Moderate | High |
| Reanimated Hidan | High | Moderate | Minor | Minor | High |
| Uzumaki Boruto | High | High | High | High | High |
| Warrior Sakura | High | High | High | High | High |
| Warlord Sakura | High | Moderate | Moderate | Moderate | High |
| 6th Mizukage Chojuro | High | Moderate | Moderate | Moderate | High |
| Uzumaki Kushina (Summer) | High | Moderate | — | — | High |
| Human Path Pain | High | Moderate | Minor | Minor | High |
| Kusanagi Kyo | High | Moderate | Moderate | Moderate | High |
| Hayate&Yugao | High | Moderate | Moderate | Moderate | High |
| Orochimaru from Boruto | High | High | High | High | High |
| Indra&Ashura | High | Moderate | Moderate | Moderate | High |
| Mitarashi Anko | High | Moderate | Moderate | Moderate | High |
| Uchiha Sarada | High | Moderate | Moderate | Moderate | High |
| Karin (Guyver) | Very High | High | High | High | Very High |
| Shikamaru Nara | High | Moderate | Moderate | Moderate | High |
| Might Gai (Gate of Death) | High | Moderate | Moderate | Moderate | High |
| Sasuke (Taka) | High | Moderate | Moderate | Moderate | High |

Conservan Tanking High+ sin HP: Shodai Hokage, Jugo Sage, Uzumaki Boruto, Warrior Sakura, Orochimaru from Boruto, Karin (Guyver). Jugo sigue entrando en la consulta exacta por FDR High; Utakata también por DEF High. Por tanto HP domina muchos resultados de Tanking, pero **no explica por sí solo los dos resultados actuales de la query**.

HP también puede elevar un perfil que tiene otro eje pico:

| Ninja | Actual | S1 | S2 | S3 | Ejes High+ originales |
| --- | --- | --- | --- | --- | --- |
| Awakened Mitsuki | Exceptional | Very High | Exceptional | Very High | ENEMY_DR_DOWN, HP, ENEMY_ATK_DOWN, FDR |
| Xmas Temari | Exceptional | Very High | Exceptional | Very High | AIR, HP, FDR, ENEMY_ATK_DOWN |
| Uchiha Madara (Moon's Eye) | Exceptional | Very High | Exceptional | Very High | ENEMY_DR_DOWN, ENEMY_ATK_DOWN, HP, FDR |
| Orochimaru (Akatsuki) | Very High | High | Very High | High | ENEMY_ATK_DOWN, HP, FDR, DEF |

## Consulta real: Ninja / Tanking + Anti-Control / AND / High+ / MAX / Formation-aware / All

La petición exacta es `profiles:[TANKING,ANTI_CONTROL], min_band:HIGH, tier:BASE, lens:null, stage:MAX, kind:NINJA`. BASE aquí significa Contribution Formation-aware, no Awakening Base. La aplicación devuelve **Jugo Sage, Utakata**, en ese orden. No existe una definición Yugito en los 81 ninjas; el compañero de Utakata es Jugo Sage. Yugao Uzuki y Hayate&Yugao son otras entidades.

La query calcula ambas bandas por separado y exige que el mínimo sea High. Ordena por bottleneck, suma de rangos, pico, nombre e ID. No existe un cutoff numérico adicional de stats ni una suma Tanking+Anti-Control que compense un perfil bajo. Hay una frontera por banda, con numerosos empates; no un único ninja «siguiente».

| Ninja | Tanking: pico → band eje → band perfil | Anti-Control: pico → band eje → band perfil | Final y razón |
| --- | --- | --- | --- |
| Jugo Sage | HP → High → High | CC_RES → High → High | ENTRA: ambos ≥High |
| Utakata | DEF → High → High | CC_RES → High → High | ENTRA: ambos ≥High |
| Uchiha Madara (Moon's Eye) | ENEMY_DR_DOWN → Very High → Exceptional (breadth +1) | CC_RES → Moderate → Moderate | NO ENTRA: ANTI_CONTROL Moderate < High |
| Hyūga Neji | AIR → High → High | sin pico → — → — | NO ENTRA: ANTI_CONTROL — < High |

### Trace de los casos prioritarios

#### Jugo Sage — AW3 / VANGUARD

TANKING: pico HP, peak High, perfil High, breadth=False; ejes High+: HP, FDR.

| Eje | Población | Valor | n | Mediana | p bruto | p usado | Ratio | Band |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| HP | NINJA · NINJA_TALENT · HP · stat:hp (ADD_PERCENT_POINTS) · TEAM · STATIC | 40 | 64 | 35 | 79.69% | 78.36% | 1.14286 | High |
| HP | NINJA · NINJA_TALENT · HP · stat:hp (ADD_PERCENT_POINTS) · SELF · STATIC | 100 | 64 | 60 | 94.53% | 44.44% | 1.66667 | Moderate |
| FDR | NINJA · NINJA_TALENT · FDR · stat:final_damage_reduction (ADD_PERCENT_POINTS) · TEAM_QUALIFIED[CATEGORY] · FORMATION | 30 | 8 | 27.5 | 75.00% | 68.18% | 1.09091 | High |
| ENEMY_ATK_DOWN | NINJA · NINJA_TALENT · ENEMY_ATK_DOWN · stat:attack (ADD_PERCENT_POINTS) · ENEMY_TEAM · STATIC | 30 | 42 | 30 | 60.71% | 60.00% | 1 | Moderate |
| AIR | NINJA · NINJA_TALENT · AIR · stat:avoid_injury (ADD_PERCENT_POINTS) · TEAM · STATIC | 30 | 13 | 30 | 26.92% | 31.25% | 1 | Minor |
| AIR | NINJA · NINJA_TALENT · AIR · stat:avoid_injury (ADD_PERCENT_POINTS) · SELF · STATIC | 60 | 81 | 70 | 14.20% | — | 0.857143 | — |

ANTI_CONTROL: pico CC_RES, peak High, perfil High, breadth=False; ejes High+: CC_RES.

| Eje | Población | Valor | n | Mediana | p bruto | p usado | Ratio | Band |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| CC_RES | NINJA · NINJA_TALENT · CC_RES · stat:control_resistance (ADD_PERCENT_POINTS) · SELF · STATIC | 60 | 46 | 55 | 95.65% | 92.86% | 1.09091 | High |

| Lente | Tanking | Anti-Control | AND High+ |
| --- | --- | --- | --- |
| All | High | High | entra |
| CARRIER | High | High | entra |
| ENABLER | High | — | no entra |
| SUPPRESSOR | Moderate | — | no entra |

#### Utakata — AW1 / SUPPORT

TANKING: pico DEF, peak High, perfil High, breadth=False; ejes High+: DEF, HP.

| Eje | Población | Valor | n | Mediana | p bruto | p usado | Ratio | Band |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| DEF | NINJA · NINJA_TALENT · DEF · stat:defense (ADD_PERCENT_POINTS) · SELF · STATIC | 40 | 7 | 30 | 78.57% | 70.00% | 1.33333 | High |
| DEF | NINJA · NINJA_TALENT · DEF · stat:defense (ADD_PERCENT_POINTS) · TEAM_QUALIFIED[CATEGORY] · FORMATION | 50 | 13 | 40 | 69.23% | 65.62% | 1.25 | High |
| HP | NINJA · NINJA_TALENT · HP · stat:hp (ADD_PERCENT_POINTS) · TEAM_QUALIFIED[CATEGORY] · FORMATION | 50 | 7 | 40 | 78.57% | 70.00% | 1.25 | High |
| HP | NINJA · NINJA_TALENT · HP · stat:hp (ADD_PERCENT_POINTS) · SELF · STATIC | 60 | 64 | 60 | 46.88% | — | 1 | — |
| AIR | NINJA · NINJA_TALENT · AIR · stat:avoid_injury (ADD_PERCENT_POINTS) · SELF · STATIC | 65 | 81 | 70 | 30.86% | — | 0.928571 | — |

| Capacidad rara | Valor | n | Razón sin banda |
| --- | --- | --- | --- |
| NINJA · NINJA_TALENT · ENEMY_DR_DOWN · stat:damage_rate (ADD_PERCENT_POINTS) · ENEMY_QUALIFIED[CATEGORY] · FORMATION | 40 | 3 | n≤3; fuera del pico |

ANTI_CONTROL: pico CC_RES, peak High, perfil High, breadth=False; ejes High+: CC_RES.

| Eje | Población | Valor | n | Mediana | p bruto | p usado | Ratio | Band |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| CC_RES | NINJA · NINJA_TALENT · CC_RES · stat:control_resistance (ADD_PERCENT_POINTS) · TEAM_QUALIFIED[CATEGORY] · FORMATION | 30 | 19 | 25 | 97.37% | 90.91% | 1.2 | High |

| Lente | Tanking | Anti-Control | AND High+ |
| --- | --- | --- | --- |
| All | High | High | entra |
| CARRIER | High | High | entra |
| ENABLER | High | High | entra |
| SUPPRESSOR | — | — | no entra |

#### Uchiha Madara (Moon's Eye) — AW1 / SUPPORT

TANKING: pico ENEMY_DR_DOWN, peak Very High, perfil Exceptional, breadth=True; ejes High+: ENEMY_DR_DOWN, ENEMY_ATK_DOWN, HP, FDR.

| Eje | Población | Valor | n | Mediana | p bruto | p usado | Ratio | Band |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| ENEMY_DR_DOWN | NINJA · NINJA_TALENT · ENEMY_DR_DOWN · stat:damage_rate (ADD_PERCENT_POINTS) · ENEMY_TEAM · STATIC | 40 | 23 | 30 | 84.78% | 80.77% | 1.33333 | Very High |
| ENEMY_ATK_DOWN | NINJA · NINJA_TALENT · ENEMY_ATK_DOWN · stat:attack (ADD_PERCENT_POINTS) · ENEMY_TEAM · STATIC | 35 | 42 | 30 | 97.62% | 94.44% | 1.16667 | High |
| HP | NINJA · NINJA_TALENT · HP · stat:hp (ADD_PERCENT_POINTS) · TEAM · STATIC | 40 | 64 | 35 | 79.69% | 78.36% | 1.14286 | High |
| HP | NINJA · NINJA_TALENT · HP · stat:hp (ADD_PERCENT_POINTS) · SELF · STATIC | 60 | 64 | 60 | 46.88% | — | 1 | — |
| FDR | NINJA · NINJA_TALENT · FDR · stat:final_damage_reduction (ADD_PERCENT_POINTS) · TEAM · STATIC | 40 | 13 | 30 | 84.62% | 78.12% | 1.33333 | High |
| AIR | NINJA · NINJA_TALENT · AIR · stat:avoid_injury (ADD_PERCENT_POINTS) · SELF · STATIC | 75 | 81 | 70 | 81.48% | 46.77% | 1.07143 | Moderate |
| DEF | NINJA · NINJA_TALENT · DEF · stat:defense (ADD_PERCENT_POINTS) · TEAM_QUALIFIED[CATEGORY] · FORMATION | 20 | 13 | 40 | 3.85% | 12.50% | 0.5 | Minor |

ANTI_CONTROL: pico CC_RES, peak Moderate, perfil Moderate, breadth=False; ejes High+: ninguno.

| Eje | Población | Valor | n | Mediana | p bruto | p usado | Ratio | Band |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| CC_RES | NINJA · NINJA_TALENT · CC_RES · stat:control_resistance (ADD_PERCENT_POINTS) · TEAM_QUALIFIED[CATEGORY] · FORMATION | 25 | 19 | 25 | 47.37% | 47.73% | 1 | Moderate |
| CC_RES | NINJA · NINJA_TALENT · CC_RES · stat:control_resistance (ADD_PERCENT_POINTS) · SELF · STATIC | 45 | 46 | 55 | 7.61% | 10.20% | 0.818182 | Minor |

| Lente | Tanking | Anti-Control | AND High+ |
| --- | --- | --- | --- |
| All | Exceptional | Moderate | no entra |
| CARRIER | High | Moderate | no entra |
| ENABLER | High | Moderate | no entra |
| SUPPRESSOR | Very High | — | no entra |

#### Hyūga Neji — AW1 / SUPPORT

TANKING: pico AIR, peak High, perfil High, breadth=False; ejes High+: AIR.

| Eje | Población | Valor | n | Mediana | p bruto | p usado | Ratio | Band |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| AIR | NINJA · NINJA_TALENT · AIR · stat:avoid_injury (ADD_PERCENT_POINTS) · TEAM · STATIC | 40 | 13 | 30 | 76.92% | 71.88% | 1.33333 | High |
| AIR | NINJA · NINJA_TALENT · AIR · stat:avoid_injury (ADD_PERCENT_POINTS) · SELF · STATIC | 70 | 81 | 70 | 53.09% | — | 1 | — |
| ENEMY_ATK_DOWN | NINJA · NINJA_TALENT · ENEMY_ATK_DOWN · stat:attack (ADD_PERCENT_POINTS) · ENEMY_TEAM · STATIC | 30 | 42 | 30 | 60.71% | 60.00% | 1 | Moderate |
| HP | NINJA · NINJA_TALENT · HP · stat:hp (ADD_PERCENT_POINTS) · TEAM · STATIC | 35 | 64 | 35 | 54.69% | 54.48% | 1 | Moderate |
| HP | NINJA · NINJA_TALENT · HP · stat:hp (ADD_PERCENT_POINTS) · SELF · STATIC | 60 | 64 | 60 | 46.88% | — | 1 | — |

ANTI_CONTROL: pico —, peak —, perfil —, breadth=False; ejes High+: ninguno.

| Eje | Población | Valor | n | Mediana | p bruto | p usado | Ratio | Band |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |

| Capacidad rara | Valor | n | Razón sin banda |
| --- | --- | --- | --- |
| NINJA · NINJA_TALENT · ENEMY_CC_RATE_DOWN · stat:control_rate (ADD_PERCENT_POINTS) · ENEMY_TEAM · STATIC | 30 | 3 | n≤3; fuera del pico |

| Lente | Tanking | Anti-Control | AND High+ |
| --- | --- | --- | --- |
| All | High | — | no entra |
| CARRIER | High | — | no entra |
| ENABLER | High | — | no entra |
| SUPPRESSOR | Moderate | — | no entra |

Utakata: DEF +40 SELF y +50 a aliados WATER dan ambos High en poblaciones diferentes; el desempate usa p usado y elige SELF +40. Anti-Control se debe **exclusivamente** a +30 CC Resistance para WATER, n=19, mediana=25, ratio=1.2, p usado=90.91%, High. No tiene CC Resistance SELF numérica en el catálogo actual. Carrier acepta esa aura porque WATER es una elección posible; no porque haya leído una Nature real. Guaranteed lo excluye de esta query. Su reducción DR −40 por Nature es rare capability n=3, no el motivo de Tanking High.

Jugo Sage: TEAM HP +40 High domina por desempate sobre FDR +30 a SUPPORT/ASSAULTER High. Jugo es VANGUARD y **no recibe ese FDR**: es Enabler, Carrier NO. SELF HP +100 es Moderate por template HP. SELF CC Resistance +60 da High: n=46, mediana=55, p usado=92.86%, ratio=1.0909. Retirando HP conserva High mediante FDR desde All, mezclando Tanking Enabler y Anti-Control Carrier; desde Carrier su Tanking sin HP sería Moderate. Guaranteed pierde ese FDR cualificado, pero conserva el HP TEAM y el CC SELF: sigue entrando.

Madara Moon's Eye: DR enemigo −40 Very High, Enemy ATK −35 High, HP TEAM +40 High y FDR TEAM +40 High suman **cuatro ejes**; breadth eleva Tanking a Exceptional. Carrier y Enabler solo llegan a High, Suppressor a Very High. Anti-Control elige aura +25 Moderate antes que SELF +45 Minor. El total propio 45+25=70 existe en `CarrierSummary.best` con FIRE/EARTH/THUNDER, sin banda; no lo usa la query. Retirar HP reduce Tanking Exceptional → Very High, pero continúa fallando Anti-Control.

Hyūga Neji: AIR TEAM +40 High lo hace Tanking High. Enemy Control Rate −30, universal y estático, pertenece a una población de solo **tres proveedores**: Kashin Koji 25, Neji 30 y Orochimaru (Akatsuki) 25. El normalizador lo aparta como rare capability, y Anti-Control no tiene otro eje puntuado: banda —. El builder sí deriva su equivalente defensivo +30 para los aliados; strategic extraction mantiene el atom enemigo y no incorpora esa proyección al total Carrier. El fallo de la query viene de normalización/representación estratégica, no de Nature ni de rol.

### Frontera inmediatamente inferior y trace de los 81 ninjas

La tabla incluye todos los candidatos; los fallos con bottleneck Moderate constituyen la primera banda inferior. El orden reproduce la clave de ranking del engine aplicada también a los excluidos, para hacer visible la frontera. El JSON adjunto conserva todas sus contribuciones, variantes y razones de normalización, incluidas capacidades raras y penalizaciones.

| Ninja | Rol / MAX | Tanking: pico → eje → perfil | Anti-Control: pico → eje → perfil | Resultado final |
| --- | --- | --- | --- | --- |
| Jugo Sage | VANGUARD / AW3 | HP → High → High | CC_RES → High → High | ENTRA |
| Utakata | SUPPORT / AW1 | DEF → High → High | CC_RES → High → High | ENTRA |
| Awakened Mitsuki | SUPPORT / AW1 | ENEMY_DR_DOWN → Very High → Exceptional (breadth +1) | CC_RES → Moderate → Moderate | No: ANTI_CONTROL Moderate |
| Uchiha Madara (Moon's Eye) | SUPPORT / AW1 | ENEMY_DR_DOWN → Very High → Exceptional (breadth +1) | CC_RES → Moderate → Moderate | No: ANTI_CONTROL Moderate |
| Xmas Temari | SUPPORT / AW1 | AIR → Very High → Exceptional (breadth +1) | CC_RES → Moderate → Moderate | No: ANTI_CONTROL Moderate |
| Daiguren Toshiro | ASSAULTER / AW1 | WEAKEN_ENEMY_ATK → Moderate → Moderate | CC_RES → Very High → Very High | No: TANKING Moderate |
| Hashirama-Madara | ASSAULTER / AW1 | DEF → Very High → Very High | CC_RES → Moderate → Moderate | No: ANTI_CONTROL Moderate |
| Hinata (Soccer Star) | VANGUARD / AW2 | ENEMY_DR_DOWN → Very High → Very High | CC_RES → Moderate → Moderate | No: ANTI_CONTROL Moderate |
| Kakashi (Kamui) | ASSAULTER / AW1 | ENEMY_DR_DOWN → Very High → Very High | CC_RES → Moderate → Moderate | No: ANTI_CONTROL Moderate |
| Karin (Guyver) | VANGUARD / AW1 | HP → Very High → Very High | CC_RES → Moderate → Moderate | No: ANTI_CONTROL Moderate |
| Otsutsuki Jigen | ASSAULTER / AW1 | HP → Very High → Very High | CC_RES → Moderate → Moderate | No: ANTI_CONTROL Moderate |
| Pain Animal Path | VANGUARD / AW1 | DEF → Very High → Very High | CC_RES → Moderate → Moderate | No: ANTI_CONTROL Moderate |
| Uzumaki Menma | SUPPORT / AW1 | ENEMY_DR_DOWN → Very High → Very High | CC_RES → Moderate → Moderate | No: ANTI_CONTROL Moderate |
| 5-tail Han | VANGUARD / AW1 | FDR → High → High | CC_RES → Moderate → Moderate | No: ANTI_CONTROL Moderate |
| 6th Mizukage Chojuro | ASSAULTER / AW1 | HP → High → High | CC_RES → Moderate → Moderate | No: ANTI_CONTROL Moderate |
| 7th hokage & shadow | VANGUARD / AW1 | HP → High → High | CC_RES → Moderate → Moderate | No: ANTI_CONTROL Moderate |
| Hades | ASSAULTER / AW1 | DEF → High → High | CC_RES → Moderate → Moderate | No: ANTI_CONTROL Moderate |
| Hayate&Yugao | ASSAULTER / AW1 | HP → High → High | CC_RES → Moderate → Moderate | No: ANTI_CONTROL Moderate |
| Hokage Candidate Danzo | ASSAULTER / AW1 | ENEMY_ATK_DOWN → High → High | CC_RES → Moderate → Moderate | No: ANTI_CONTROL Moderate |
| Hotaru | ASSAULTER / AW1 | DEF → High → High | CC_RES → Moderate → Moderate | No: ANTI_CONTROL Moderate |
| Human Path Pain | ASSAULTER / AW1 | HP → High → High | CC_RES → Moderate → Moderate | No: ANTI_CONTROL Moderate |
| Jiongu Kakuzu | VANGUARD / AW1 | SPECIAL_DEF → Moderate → Moderate | CC_RES → High → High | No: TANKING Moderate |
| Kimono Kurenai | SUPPORT / AW1 | AIR → High → High | CC_RES → Moderate → Moderate | No: ANTI_CONTROL Moderate |
| Kusanagi Kyo | ASSAULTER / AW2 | HP → High → High | CC_RES → Moderate → Moderate | No: ANTI_CONTROL Moderate |
| Might Gai (Gate of Death) | ASSAULTER / AW1 | HP → High → High | CC_RES → Moderate → Moderate | No: ANTI_CONTROL Moderate |
| Reanimated Deidara | ASSAULTER / AW1 | ENEMY_DR_DOWN → High → High | CC_RES → Moderate → Moderate | No: ANTI_CONTROL Moderate |
| Reanimated Hidan | SUPPORT / AW1 | HP → High → High | CC_RES → Moderate → Moderate | No: ANTI_CONTROL Moderate |
| Sai (Errant Knight) | VANGUARD / AW1 | SPECIAL_DEF → High → High | CC_RES → Moderate → Moderate | No: ANTI_CONTROL Moderate |
| Sasuke (Taka) | ASSAULTER / AW1 | HP → High → High | CC_RES → Moderate → Moderate | No: ANTI_CONTROL Moderate |
| Shodai Hokage | ASSAULTER / AW3 | HP → High → High | CC_RES → Moderate → Moderate | No: ANTI_CONTROL Moderate |
| Summer Pain | SUPPORT / AW1 | DEF → High → High | CC_RES → Moderate → Moderate | No: ANTI_CONTROL Moderate |
| Uchiha Hikari | SUPPORT / AW1 | AIR → High → High | CC_RES → Moderate → Moderate | No: ANTI_CONTROL Moderate |
| Uchiha Sarada | SUPPORT / AW1 | HP → High → High | CC_RES → Moderate → Moderate | No: ANTI_CONTROL Moderate |
| Uzumaki Boruto | VANGUARD / AW2 | HP → High → High | CC_RES → Moderate → Moderate | No: ANTI_CONTROL Moderate |
| Uzumaki Kushina (Summer) | ASSAULTER / AW1 | HP → High → High | CC_RES → Moderate → Moderate | No: ANTI_CONTROL Moderate |
| Warlord Sakura | ASSAULTER / AW1 | HP → High → High | CC_RES → Moderate → Moderate | No: ANTI_CONTROL Moderate |
| Warrior Sakura | VANGUARD / AW2 | HP → High → High | CC_RES → Moderate → Moderate | No: ANTI_CONTROL Moderate |
| 7-tail Fuu | ASSAULTER / AW1 | ENEMY_ATK_DOWN → Moderate → Moderate | CC_RES → Moderate → Moderate | No: TANKING Moderate, ANTI_CONTROL Moderate |
| Awakened Kawaki | ASSAULTER / AW1 | ENEMY_ATK_DOWN → Moderate → Moderate | CC_RES → Moderate → Moderate | No: TANKING Moderate, ANTI_CONTROL Moderate |
| Christmas Mito | SUPPORT / AW1 | ENEMY_ATK_DOWN → Moderate → Moderate | CC_RES → Moderate → Moderate | No: TANKING Moderate, ANTI_CONTROL Moderate |
| Cyber Naruto | ASSAULTER / AW1 | HP → Moderate → Moderate | CC_RES → Moderate → Moderate | No: TANKING Moderate, ANTI_CONTROL Moderate |
| Hiruko Sasori | ASSAULTER / AW1 | AIR → Moderate → Moderate | CC_RES → Moderate → Moderate | No: TANKING Moderate, ANTI_CONTROL Moderate |
| Kamado Nezuko | SUPPORT / AW1 | ENEMY_ATK_DOWN → Moderate → Moderate | CC_RES → Moderate → Moderate | No: TANKING Moderate, ANTI_CONTROL Moderate |
| Kawaki | ASSAULTER / AW1 | ENEMY_ATK_DOWN → Moderate → Moderate | CC_RES → Moderate → Moderate | No: TANKING Moderate, ANTI_CONTROL Moderate |
| Naruto (6-tails mode) | ASSAULTER / AW1 | HP → Moderate → Moderate | CC_RES → Moderate → Moderate | No: TANKING Moderate, ANTI_CONTROL Moderate |
| Natsu Dragneel | SUPPORT / AW2 | ENEMY_ATK_DOWN → Moderate → Moderate | CC_RES → Moderate → Moderate | No: TANKING Moderate, ANTI_CONTROL Moderate |
| Susano Itachi&Sasuke | SUPPORT / AW1 | ENEMY_ATK_DOWN → Moderate → Moderate | CC_RES → Moderate → Moderate | No: TANKING Moderate, ANTI_CONTROL Moderate |
| Urashiki Ōtsutsuki | ASSAULTER / AW1 | WEAKEN_ENEMY_ATK → Moderate → Moderate | CC_RES → Moderate → Moderate | No: TANKING Moderate, ANTI_CONTROL Moderate |
| Boa Hancock | VANGUARD / AW1 | HP → High → High | CC_RES → Minor → Minor | No: ANTI_CONTROL Minor |
| 4-Tail Roshi | ASSAULTER / AW2 | FDR → Moderate → Moderate | CC_RES → Minor → Minor | No: TANKING Moderate, ANTI_CONTROL Minor |
| Reanimated Hanzo | VANGUARD / AW1 | AIR → Minor → Minor | CC_RES → Moderate → Moderate | No: TANKING Minor, ANTI_CONTROL Moderate |
| Terumi Mei | SUPPORT / AW1 | ENEMY_ATK_DOWN → Moderate → Moderate | CC_RES → Minor → Minor | No: TANKING Moderate, ANTI_CONTROL Minor |
| Shizuka | ASSAULTER / AW2 | HP → Minor → Minor | CC_RES → Minor → Minor | No: TANKING Minor, ANTI_CONTROL Minor |
| Uchiha Mikoto | ASSAULTER / AW1 | HP → Minor → Minor | CC_RES → Minor → Minor | No: TANKING Minor, ANTI_CONTROL Minor |
| Sakon Ukon | SUPPORT / BASE | ENEMY_ATK_DOWN → Very High → Exceptional (breadth +1) | sin pico → — → — | No: ANTI_CONTROL — |
| Orochimaru (Akatsuki) | SUPPORT / AW1 | ENEMY_ATK_DOWN → High → Very High (breadth +1) | sin pico → — → — | No: ANTI_CONTROL — |
| Hyūga Neji | SUPPORT / AW1 | AIR → High → High | sin pico → — → — | No: ANTI_CONTROL — |
| Indra&Ashura | SUPPORT / AW1 | HP → High → High | sin pico → — → — | No: ANTI_CONTROL — |
| Kashin Koji | VANGUARD / AW1 | AIR → High → High | sin pico → — → — | No: ANTI_CONTROL — |
| Kurotsuchi | SUPPORT / AW1 | AIR → High → High | sin pico → — → — | No: ANTI_CONTROL — |
| Mitarashi Anko | SUPPORT / AW1 | HP → High → High | sin pico → — → — | No: ANTI_CONTROL — |
| Orochimaru from Boruto | SUPPORT / AW1 | HP → High → High | sin pico → — → — | No: ANTI_CONTROL — |
| Sage Dragon Kabuto | SUPPORT / AW2 | ENEMY_ATK_DOWN → High → High | sin pico → — → — | No: ANTI_CONTROL — |
| Shikamaru Nara | SUPPORT / AW1 | HP → High → High | sin pico → — → — | No: ANTI_CONTROL — |
| Baryon Naruto | SUPPORT / AW1 | ENEMY_ATK_DOWN → Moderate → Moderate | sin pico → — → — | No: TANKING Moderate, ANTI_CONTROL — |
| Hyakki Sasori | SUPPORT / AW1 | WEAKEN_ENEMY_ATK → Moderate → Moderate | sin pico → — → — | No: TANKING Moderate, ANTI_CONTROL — |
| Legend Madara | SUPPORT / AW2 | AIR → Moderate → Moderate | sin pico → — → — | No: TANKING Moderate, ANTI_CONTROL — |
| Miko Shion | SUPPORT / AW2 | ENEMY_DR_DOWN → Moderate → Moderate | sin pico → — → — | No: TANKING Moderate, ANTI_CONTROL — |
| Tsunade-Sakura (Summer) | SUPPORT / AW1 | AIR → Moderate → Moderate | sin pico → — → — | No: TANKING Moderate, ANTI_CONTROL — |
| 1-Tail Gaara | ASSAULTER / AW2 | sin pico → — → — | CC_RES → Minor → Minor | No: TANKING —, ANTI_CONTROL Minor |
| Armored Jiraiya | ASSAULTER / AW1 | sin pico → — → — | CC_RES → Minor → Minor | No: TANKING —, ANTI_CONTROL Minor |
| Cursed Tayuya | SUPPORT / AW3 | AIR → Minor → Minor | sin pico → — → — | No: TANKING Minor, ANTI_CONTROL — |
| Gekko Hayate | ASSAULTER / AW1 | sin pico → — → — | CC_RES → Minor → Minor | No: TANKING —, ANTI_CONTROL Minor |
| Hinata the Last | SUPPORT / AW1 | HP → Minor → Minor | sin pico → — → — | No: TANKING Minor, ANTI_CONTROL — |
| Kyūbi Minato | SUPPORT / AW1 | HP → Minor → Minor | sin pico → — → — | No: TANKING Minor, ANTI_CONTROL — |
| Mitsuki | SUPPORT / AW1 | AIR → Minor → Minor | sin pico → — → — | No: TANKING Minor, ANTI_CONTROL — |
| Naraka Path Pain | SUPPORT / AW2 | AIR → Minor → Minor | sin pico → — → — | No: TANKING Minor, ANTI_CONTROL — |
| Snow Sakura | SUPPORT / AW1 | HP → Minor → Minor | sin pico → — → — | No: TANKING Minor, ANTI_CONTROL — |
| Uzumaki Naruko | SUPPORT / AW1 | HP → Minor → Minor | sin pico → — → — | No: TANKING Minor, ANTI_CONTROL — |
| Yugao Uzuki | SUPPORT / AW1 | sin pico → — → — | sin pico → — → — | No: TANKING —, ANTI_CONTROL — |
| Ōtsutsuki Isshiki | SUPPORT / AW1 | sin pico → — → — | sin pico → — → — | No: TANKING —, ANTI_CONTROL — |

## Point of view = All: comportamiento desde el código

`GuidedDiscovery.tsx` convierte ALL en `lens:null`. `DiscoveryRequest::profile_request` lo pasa sin transformación. `ProfileRequest::admits` usa `lens.is_none_or(...)`: null **no filtra por lentes**. Se evalúa una sola colección de atoms, no tres perfiles de los que escoger el mejor resultado final.

Las lentes sí se solapan: un aura ALLY con `include_self:true` recibe Enabler y también Carrier si el propio ninja cumple el selector para alguna Nature. Self solo llega a Carrier; Enemy solo a Suppressor. All no duplica un atom por tener dos lentes. Conserva todos los efectos admitidos por tier, incluyendo penalizaciones/capacidades que luego se presentan aparte.

No suma Carrier + Enabler + Suppressor. Sí suma atoms estáticos idénticos en stat/selector/unidad dentro de una contribución; el resto se resuelve por mejor variante, mejor contribución de cada eje y pico del perfil. Breadth puede reunir ejes de varias lentes y superar **el máximo de las bandas de lente individuales**. Madara lo demuestra: All Exceptional, Carrier High, Enabler High, Suppressor Very High.

Una señal aliada puede hacer pasar un perfil aunque Carrier sea bajo o no alcance al proveedor: All no exige intersección de lentes y el AND se aplica solo a las dos bandas finales. Tampoco exige una sola Nature común a todos los ejes que justifican un perfil. En los dos resultados actuales ambos pasan también Carrier; Utakata pasa además Enabler. Jugo tiene Anti-Control Enabler — y Carrier High. Neji falla All porque su señal enemiga es rare y Madara porque las partes CC 45/25 no se totalizan para la banda.

El copy `Everything it gives to itself, its allies and against enemies` describe razonablemente el **alcance de señales**, pero puede inducir a una lectura de beneficio efectivo agregado, simultáneo y aplicable a una formación. No explica que gana el mejor eje, que All puede mezclar lentes para breadth o que el tier conserva destinatarios cualificados sin validar una formación. El copy Carrier `What it effectively gives to itself` también puede confundirse con la banda de un total efectivo; actualmente la banda aún procede de partes separadas. No se modifica la UI.

## Contribution: Guaranteed, Formation-aware y Potential

`Tier::Guaranteed` admite solo STATIC. `Tier::Base` (UI Formation-aware) admite STATIC+FORMATION. `Tier::Potential` añade CONDITIONAL+EVENT a magnitud nominal. TEXT_ONLY nunca puntúa y una capacidad o stat no soportada tampoco se transforma automáticamente en valor puntuable al escoger Potential. Las poblaciones MAX se construyen antes de seleccionar tier/lens; cambiar la lente o tier no crea un benchmark a medida.

Availability mira primero trigger: distinto de ALWAYS → EVENT, incluso si también tiene chance o selector. Para ALWAYS, `static_blocker` rechaza cálculo NONE, extensiones de efecto/target, timing no inmediato, lifetime distinto de WHILE_SOURCE_ACTIVE, condiciones no vacías, chance<100, RANDOM o HIGHEST/LOWEST. Cantidad limitada añade QUANTITY_SELECTION. Estos casos son CONDITIONAL. Si no hay bloqueo y existe cualquier qualifier → FORMATION; sin qualifier → STATIC. Guaranteed no significa siempre beneficioso para el propio ninja: admite auras aliadas/enemigas universales y los efectos con chance=100.

Formation-aware **conserva** el selector y su importe nominal. No recibe una formación, no busca aliados, no prueba que una formación compatible exista, no cuenta cuántos destinatarios hay ni valida compatibilidad conjunta entre auras. El texto «needs the right formation» comunica la condición, pero «aware» puede sugerir que se ha inspeccionado la formación real. Solo el cálculo de CarrierReach del propio ninja prueba si él puede recibir cada señal mediante el mismo `target_candidates` del engine.

| Restricción | Tratamiento exacto | Ejemplo real |
| --- | --- | --- |
| Nature | FORMATION; alternativas dentro de la lista. Carrier prueba una Nature cada vez y conserva NATURES compatibles. | Utakata +30 CC para WATER: elegible Carrier; best=30 con WATER, guaranteed=0. |
| Role | FORMATION/CATEGORY; la lente Carrier exige el rol real del ninja; no inventa un cambio de rol. | Jugo FDR +30 a SUPPORT/ASSAULTER no alcanza al propio VANGUARD, pero All/Enabler sí lo conserva; Hashirama-Madara shields por rol alcanzan solo el tipo de defensa compatible. |
| Gender | FORMATION/CATEGORY; metadata de género conocida, no inferencia por nombre. | Shizuka +10 Control Rate a FEMALE incluye a la propia Shizuka; Snow Sakura +30 DR a MALE no la alcanza. |
| Character / group | FORMATION/IDENTITY; usa IDs y membresías curadas, conserva grupos incompletos. | Kawaki AIR+30/DEF+40 para su grupo nombrado es Enabler; Awakened Kawaki CC+10 para Awakened Mitsuki no es Carrier del proveedor. |
| Main character | FORMATION/IDENTITY; ninja_actor.is_main_character=false. El aliado main no se inventa. | Sarada AW1 concede Resistance to Ignore Defense +40 al main: Enabler, Carrier NO; counter con población rara n=1. |
| Combat type | FORMATION/CATEGORY; Carrier exige tipo conocido coincidente. | Se lee el campo por la misma regla target_candidates aunque no haya un caso en la consulta prioritaria. |
| Selection / quantity / ranking | RANDOM, HIGHEST/LOWEST o quantity → CONDITIONAL si ALWAYS; solo Potential admite. | Orochimaru (Akatsuki) AIR +50 al aliado de menor HP, quantity=1 y CURRENT_HP. No equivale a aura TEAM. |
| Extensions | Unsupported target/effect extensions bloquean en CONDITIONAL; no se interpretan como compatibilidad probada. | El selector completo permanece en la evidencia; no se elimina su restricción. |
| Combinación | AND entre tipos de restricción; OR entre valores de una misma lista; group usa any intersección. | Elegir WATER no salva un mismatch de rol, género, identidad ni main. |

Si una Nature compatible permite que el proveedor se beneficie, Formation-aware ya admite ese atom en Carrier. Guaranteed lo excluye por estar cualificado. El total Carrier suma partes estáticas y FORMATION simultáneas, con misma stat/operation/cap, y maximiza **una** Nature: auras de naturalezas mutuamente excluyentes no se suman todas. Conditional/Event no se añaden a guaranteed/best; Potential las lista como NOT_SIMULTANEOUS. El perfil Potential sí puede escoger una contribución de evento mejor que la estática, sin ponderar probabilidad, uptime ni coste.

## Nature y Guided Discovery: actual frente a Best compatible Nature

En una formación/build real, `ninja_actor` usa la Nature del perfil y `target_candidates` comprueba esa Nature. Guided Discovery no consulta una Nature de build para MAX (Current solo selecciona despertar). La extracción actual ya ensaya `Nature::ALL` para marcar elegibilidad Carrier. Por tanto **la lectura actual de Carrier ya conoce que existe una Nature compatible**; lo que falta para la banda es utilizar el total efectivo, no descubrir por primera vez esa Nature.

`CarrierSummary` da `guaranteed`, `best`, `best_natures` y `with_nature`. Madara conoce 45 y 70. `profile_result` trabaja antes con contribuciones independientes por población y no consume ese 70. Cambiar solamente el selector a «best Nature» sin alterar cómo se construye la banda no cambiaría su Moderate.

Para cuantificar otra lectura se construye, exclusivamente aquí, una población homogénea **effective Carrier CC Resistance best**: una cifra positiva por ninja a MAX/Formation-aware, n=57, mediana=55, universo=81. Se normalizan sus totales con la función Rust actual. Esto es una propuesta de benchmark coherente para el escenario, no una clasificación vigente. No se compara 70 con una población de auras +25 ni se injerta el total en la población SELF. Tampoco incluye la proyección defensiva de Enemy Control Rate Down que strategic Carrier no suma.

| Ninja | Anti-Control actual All / Carrier | Total guaranteed → best | Best Natures | Band best total diagnóstica | p bruto / usado; ratio |
| --- | --- | --- | --- | --- | --- |
| Uchiha Madara (Moon's Eye) | Moderate / Moderate | 45 → 70 | FIRE, EARTH, THUNDER | High | 75.44% / 74.17%; 1.27273 |
| Hashirama-Madara | Moderate / Moderate | 55 → 80 | FIRE, WATER, EARTH | Very High | 91.23% / 89.17%; 1.45455 |
| Otsutsuki Jigen | Moderate / Moderate | 55 → 80 | WATER, EARTH, THUNDER | Very High | 91.23% / 89.17%; 1.45455 |
| Warrior Sakura | Moderate / Moderate | 55 → 80 | FIRE, WATER, EARTH | Very High | 91.23% / 89.17%; 1.45455 |
| 7-tail Fuu | Moderate / Moderate | 55 → 80 | FIRE, WATER, EARTH | Very High | 91.23% / 89.17%; 1.45455 |
| Hokage Candidate Danzo | Moderate / Moderate | 55 → 80 | FIRE, EARTH, THUNDER | Very High | 91.23% / 89.17%; 1.45455 |
| Kakashi (Kamui) | Moderate / Moderate | 55 → 80 | FIRE, EARTH, THUNDER | Very High | 91.23% / 89.17%; 1.45455 |
| Awakened Mitsuki | Moderate / Moderate | 30 → 55 | FIRE, WATER, EARTH | Moderate | 51.75% / 51.67%; 1 |
| Utakata | High / High | -0 → 30 | WATER | Minor | 19.30% / 20.83%; 0.545455 |
| Uchiha Hikari | Moderate / Moderate | -0 → 25 | WATER, EARTH, THUNDER | Minor | 8.77% / 10.83%; 0.454545 |

Manteniendo Tanking All actual y reemplazando **solo en escenario** Anti-Control por la banda del best total, los candidatos serían: Otsutsuki Jigen, Shodai Hokage, Jugo Sage, Uzumaki Boruto, 5-tail Han, Warrior Sakura, Hashirama-Madara, Hokage Candidate Danzo, Sai (Errant Knight), Uchiha Madara (Moon's Eye), Kakashi (Kamui), Hinata (Soccer Star), Sasuke (Taka). Utakata pasaría de High por aura excepcional en su población a Minor por total propio 30 global; Madara pasaría Moderate → High. Esto demuestra que «discovery como lo construyo para aprovechar sus pasivas» y «mejor aura que aporta» responden preguntas distintas. Elegir un benchmark de totales afecta a todo el catálogo, no solo al caso de Madara.

## Anti-Control por rol del proveedor

Distribuciones MAX/Formation-aware; los roles son 13 Vanguard, 30 Assaulter y 38 Supporter. En cada distribución n cuenta proveedores con contribución positiva, no ceros ficticios. El universo sí conserva todos los ninjas del rol para templates. TEAM se desglosa por alcance: no suma fuentes de diferentes auras ni mezcla aliados con enemigos.

| Señal/población | Rol | n / universo | Valores ordenados | Mediana |
| --- | --- | --- | --- | --- |
| CC_RES / SELF · STATIC | VANGUARD | 12 / 13 | 50, 55, 55, 55, 55, 55, 55, 55, 55, 55, 60, 60 | 55 |
| CC_RES / SELF · STATIC | ASSAULTER | 30 / 30 | 50, 50, 50, 50, 50, 50, 55, 55, 55, 55, 55, 55, 55, 55, 55, 55, 55, 55, 55, 55, 55, 55, 55, 55, 55, 55, 55, 55, 55, 75 | 55 |
| CC_RES / SELF · STATIC | SUPPORT | 4 / 38 | 30, 30, 30, 45 | 30 |
| CC_RES / TEAM · STATIC | VANGUARD | 2 / 13 | 20, 25 | 22.5 |
| CC_RES / TEAM · STATIC | ASSAULTER | 2 / 30 | 15, 25 | 20 |
| CC_RES / TEAM · STATIC | SUPPORT | 3 / 38 | 25, 25, 25 | 25 |
| CC_RES / TEAM_QUALIFIED[CATEGORY] · FORMATION | VANGUARD | 2 / 13 | 25, 25 | 25 |
| CC_RES / TEAM_QUALIFIED[CATEGORY] · FORMATION | ASSAULTER | 6 / 30 | 25, 25, 25, 25, 25, 25 | 25 |
| CC_RES / TEAM_QUALIFIED[CATEGORY] · FORMATION | SUPPORT | 11 / 38 | 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 30 | 25 |
| CC_RES / TEAM_QUALIFIED[IDENTITY] · FORMATION | VANGUARD | 1 / 13 | 20 | 20 |
| CC_RES / TEAM_QUALIFIED[IDENTITY] · FORMATION | ASSAULTER | 2 / 30 | 10, 20 | 15 |
| CC_RES / TEAM_QUALIFIED[IDENTITY] · FORMATION | SUPPORT | 0 / 38 | — | 0 |
| ENEMY_CC_RATE_DOWN / ENEMY_TEAM · STATIC | VANGUARD | 1 / 13 | 25 | 25 |
| ENEMY_CC_RATE_DOWN / ENEMY_TEAM · STATIC | ASSAULTER | 0 / 30 | — | 0 |
| ENEMY_CC_RATE_DOWN / ENEMY_TEAM · STATIC | SUPPORT | 2 / 38 | 25, 30 | 27.5 |
| ENEMY_CC_RATE_DOWN / ENEMY_QUALIFIED[CATEGORY] · FORMATION | VANGUARD | 0 / 13 | — | 0 |
| ENEMY_CC_RATE_DOWN / ENEMY_QUALIFIED[CATEGORY] · FORMATION | ASSAULTER | 0 / 30 | — | 0 |
| ENEMY_CC_RATE_DOWN / ENEMY_QUALIFIED[CATEGORY] · FORMATION | SUPPORT | 3 / 38 | 15, 20, 30 | 20 |

### Effective Carrier CC Resistance, mejor Nature compatible

| Rol | n / universo | Valores ordenados | Mediana | Template diagnóstico |
| --- | --- | --- | --- | --- |
| VANGUARD | 12 / 13 | 50, 55, 55, 55, 55, 60, 60, 75, 75, 80, 80, 80 | 60 | {'baseline': 60.0, 'kind': 'MEDIAN', 'share': 0.9230769230769231} |
| ASSAULTER | 30 / 30 | 50, 50, 50, 50, 50, 50, 55, 55, 55, 55, 55, 55, 55, 55, 55, 55, 55, 55, 55, 55, 55, 70, 75, 80, 80, 80, 80, 80, 80, 80 | 55 | {'baseline': 55.0, 'kind': 'MEDIAN', 'share': 1.0} |
| SUPPORT | 15 / 38 | 25, 25, 25, 25, 25, 25, 25, 25, 25, 25, 30, 30, 55, 55, 70 | 25 | — |

### Madara Support: posiciones exactas

| Lectura | Valor | Posición descendente | n / mediana | p bruto / usado | Ratio | Band |
| --- | --- | --- | --- | --- | --- | --- |
| SELF global | 45 | 43 de 46 | 46 / 55 | 7.61% / 10.20% | 0.818182 | Minor |
| SELF entre Supports (diagnóstico) | 45 | 1 de 4 | 4 / 30 | 87.50% / 71.43% | 1.5 | High |
| Effective Carrier global best (diagnóstico) | 70 | 14–15 de 57 | 57 / 55 | 75.44% / 74.17% | 1.27273 | High |
| Effective Carrier entre Supports best (diagnóstico) | 70 | 1 de 15 | 15 / 25 | 96.67% / 88.89% | 2.8 | Very High |

Son **4/38 Supports con CC Resistance SELF explícita**, a MAX:

| Support | CC SELF | Banda global SELF | Band role diagnóstico |
| --- | --- | --- | --- |
| Terumi Mei | 30 | Minor | Moderate |
| Susano Itachi&Sasuke | 30 | Minor | Moderate |
| Awakened Mitsuki | 30 | Minor | Moderate |
| Uchiha Madara (Moon's Eye) | 45 | Minor | High |

Con auras propias alcanzables, **15/38 Supports** tienen effective Carrier CC positiva. Es un concepto distinto de SELF explícita. Madara es primero en ambos grupos. Con los thresholds actuales el escenario de total da **High global y Very High entre Supports**, no Exceptional: p usado entre Supports=88.89% queda por debajo de 93%. El outlier robusto no salta ese guard. SELF por rol da High con n=4. «Exceptional among Supports» sería una futura decisión de presentación/benchmark, no el resultado matemático de aplicar hoy las mismas reglas a ese subconjunto. Los valores e IDs completos de todos los Supports y roles quedan en el JSON.

## Control y equivalencias mecánicas

### Qué se puede confirmar y qué continúa abierto

El scorer no ejecuta el éxito de CC: clasifica stats estructuradas. No hay una fórmula general de éxito CC certificada en `stats.json` ni un simulador que permita verificarla. La búsqueda externa adicional no aportó una fuente primaria del juego para fijar esa fórmula; no se adopta evidencia de wikis ni de otros juegos. La evidencia local sí confirma `Enemy Control Rate Down` → equivalente defensivo positivo de CC Resistance, y el engine `defensive.rs` ya lo deriva para destinatarios/oponentes cubiertos. No existe allí una proyección simétrica ofensiva para Enemy CC Resistance Down.

Por tanto, **Control Rate +30 y Enemy CC Resistance −30 son equivalentes en la diferencia neta de CC si el éxito usa `base + ControlRate_atacante − CCResistance_defensor` y comparten objetivo/tiempo/operación/caps**. Algebraicamente `(C+30)−R = C−(R−30)`. No basta para certificar equivalencia universal del juego: un suelo/cap aplicado a R antes de restar, inmunidad categórica, duración, limpieza, atacante o enemigo no cubierto puede romperla. La inmunidad categórica documentada es absoluta para el estado e independiente de Control Rate; no es una resistencia de 100.

En daño directo, la fórmula de referencia local sí contiene `DR_ef − AIR_ef`. AIR +X y Enemy DR −X reducen ese diferencial en X cuando ambos permanecen en el tramo lineal y cubren el mismo enfrentamiento. Cada stat tiene suelo 0 en la hoja: no son intercambiables sin condiciones cuando DR reducido llega al suelo. No se generaliza a DoT/Pierce, donde esos factores no aparecen. CC Resistance +X y Enemy Control Rate −X siguen la equivalencia defensiva ya implementada, siempre con el alcance enemigo correspondiente.

### Hinata / Chojuro y poblaciones separadas

La Hinata relevante es **Hinata the Last**. Hinata Soccer Star no tiene un eje Control puntuado en MAX/Formation-aware; no se confunden ambas variantes. Hinata the Last aporta Control Rate +30 a aliados WATER/WIND/FIRE y obtiene Moderate; Chojuro reduce CC Resistance enemiga 30 a FIRE y obtiene High.

| Ejemplo / efecto nominal | Población | Valor | n | Mediana | p bruto | p usado | Ratio | Band |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Hinata the Last / Control Rate +30 | NINJA · NINJA_TALENT · CC_RATE · stat:control_rate (ADD_PERCENT_POINTS) · TEAM_QUALIFIED[CATEGORY] · FORMATION | 30 | 23 | 30 | 65.22% | 63.46% | 1 | Moderate |
| Chojuro / Enemy CC Res −30 | NINJA · NINJA_TALENT · ENEMY_CC_RES_DOWN · stat:control_resistance (ADD_PERCENT_POINTS) · ENEMY_QUALIFIED[CATEGORY] · FORMATION | 30 | 7 | 15 | 85.71% | 75.00% | 2 | High |
| Neji / AIR TEAM +40 | NINJA · NINJA_TALENT · AIR · stat:avoid_injury (ADD_PERCENT_POINTS) · TEAM · STATIC | 40 | 13 | 30 | 76.92% | 71.88% | 1.33333 | High |
| Madara / Enemy DR −40 | NINJA · NINJA_TALENT · ENEMY_DR_DOWN · stat:damage_rate (ADD_PERCENT_POINTS) · ENEMY_TEAM · STATIC | 40 | 23 | 30 | 84.78% | 80.77% | 1.33333 | Very High |
| Terumi Mei / CC Res SELF +30 | NINJA · NINJA_TALENT · CC_RES · stat:control_resistance (ADD_PERCENT_POINTS) · SELF · STATIC | 30 | 46 | 55 | 3.26% | 6.12% | 0.545455 | Minor |
| Utakata / CC Res WATER +30 | NINJA · NINJA_TALENT · CC_RES · stat:control_resistance (ADD_PERCENT_POINTS) · TEAM_QUALIFIED[CATEGORY] · FORMATION | 30 | 19 | 25 | 97.37% | 90.91% | 1.2 | High |
| Neji / Enemy CC Rate −30 | NINJA · NINJA_TALENT · ENEMY_CC_RATE_DOWN · stat:control_rate (ADD_PERCENT_POINTS) · ENEMY_TEAM · STATIC | 30 | 3 | 25 | 83.33% | — | 1.2 | — |

El +30 de Hinata está en n=23, mediana30, p usado63.46%: rank alcanza High, pero ratio1 lo limita a Moderate. El −30 de Chojuro está en n=7, mediana15, p usado75%, ratio2: High. No se puntuó más probabilidad absoluta de éxito: se puntuó mayor desviación dentro de **otra fuente de efecto y alcance**. Hinata beneficia atacantes aliados de tres Natures frente a cualquier enemigo; Chojuro beneficia ataques contra enemigos FIRE. Equivalencia por enfrentamiento no equivale a igual cobertura de formación.

El mismo contraste aparece en AIR +40 TEAM (High) frente a Enemy DR −40 universal (Very High), aunque el decremento lineal de DR−AIR sea 40 en ambos casos. El valor CC defensivo 30 da Minor SELF, High como aura WATER y ninguna banda como reducción universal de CC Rate enemigo (rare n=3). Es evidencia concreta de que el sistema mide **distinción relativa de la stat de origen dentro de su población**, no magnitud unificada del efecto mecánico final. «Rare» no da un rango superior: puede excluir una defensa del filtro por completo.

Las separaciones no son arbitrarias: conservan ámbito y disponibilidad, que importan estratégicamente. El problema probable está en usar esa distinción como representación completa de potencia sin una métrica mecánica complementaria. La equivalencia requiere conservar cobertura, operación/caps, trigger y evitar doble conteo de acción literal y proyección.

## Referencias de código

- [Filtro de lentes, poblaciones, agregación, pico y breadth](../../crates/engine/src/strategic/profile.rs): `PopulationKey::of`, `signature`, `contributions`, `Tier::admits`, `ProfileRequest::admits`, `evaluate`, `profile_result`.
- [Extracción, elegibilidad Carrier y disponibilidad](../../crates/engine/src/strategic/extract.rs): `Carrier::reach`, `scope_key`, `availability`, `Emitter::effect`.
- [Totales Carrier y Nature compatible](../../crates/engine/src/strategic/carrier.rs): `CarrierTotal::with_nature`, `carrier_summary`.
- [Bandas y rare/template/shrinkage](../../crates/engine/src/strategic/normalize.rs): `PopulationStats::new`, `normalize`.
- [AND, cutoff y ranking](../../crates/engine/src/strategic/query.rs): `match_profile`, `rank_matches`.
- [Ruta de Guided Discovery](../../crates/application/src/strategic_discovery.rs): `DiscoveryRequest::profile_request`, `DiscoveryIndex::build`, `discover`.
- [Selector y bloqueo estático](../../crates/engine/src/lib.rs): `target_candidates`, `static_blocker`; [Actor real del Ninja](../../crates/engine/src/ninja_build.rs): `ninja_actor`.
- [Proyección defensiva que sí usa el builder](../../crates/engine/src/defensive.rs): `control_rate_reduction`, `derive`, `opponent_is_covered`.
- [Copy actual](../../frontend/src/i18n/discovery.ts), [ALL → lens:null](../../frontend/src/GuidedDiscovery.tsx), [vocabulario de ejes](../../crates/engine/src/strategic/classify.rs), [reglas de mecánicas](../../data/intake/package/stats.json).
- Análisis mecánico de referencia: `C:/IA/STRATEGIC-PROFILES-ANALYSIS.md`, §3.1/§3.2 y hoja `Damage_formula_En.xlsx` conservada en su material de apoyo. No se afirma que sea una fórmula universal certificada del servidor.

## Prioridad de revisión

### A — Probable problema semántico del scoring

1. **Rare capability elimina defensa numérica equivalente del filtro.** Neji −30 Enemy CC Rate tiene Anti-Control —; el builder lo reconoce como defensa efectiva. Es el caso más nítido de representación distinta para una misma contribución conocida.
2. **HP puede dominar Tanking sin mitigación High.** 16/22 picos HP High+ caen por debajo de High al quitar HP; Jigen es Very High con segundo eje Moderate. Evaluar separar Mitigation y Survivability/HP antes de decidir un cap o un peso.
3. **Partes separadas no reflejan Carrier total.** Madara 45+25=70 existe pero queda Moderate. Utakata aura30 es High mientras total propio30 es bajo globalmente. Aclarar qué pregunta responde cada banda y evaluar poblaciones homogéneas de totales.
4. **Equivalencias separadas producen bandas diferentes para el mismo delta nominal.** Hinata +30 Moderate vs Chojuro −30 High; AIR40 High vs EnemyDR40 Very High. Hace falta conservar cobertura y confirmar la fórmula CC antes de unificar ejes.
5. **Breadth mezcla contextos y HP sin validación conjunta; costes no reducen banda.** Madara Exceptional sale de cuatro ejes en varias lentes; Karin HP +50 es pico Very High aunque su total propio incluye HP−25; Hinata Soccer Star conserva su penalización FDR−50 separada. Revisar si el perfil promete valor estratégico neto o solo señales positivas destacadas.

### B — Contexto insuficiente

1. **Nature:** Carrier conoce compatibilidad existencial y el total best, pero la banda no totaliza ni valida una Nature común para todos los ejes. En formación debe usarse Nature real; discovery puede mostrar el best con Natures explícitas.
2. **Rol del proveedor:** Madara SELF45 es 43/46 global y 1/4 entre Supports. Su total70 es High global y Very High entre Supports con el mismo normalizador. Una segunda referencia puede aportar contexto sin sustituir el benchmark global.
3. **Alcance enemigo y aliados efectivos:** All/Formation-aware conservan condiciones nominales sin oposición/formación real. No equivalen a «lo recibe mi ninja contra cualquier enemigo» ni al ledger defensivo del builder.
4. **Datos incompletos:** grupos curados incompletos, texto no modelado y CC Application parcial permanecen visibles en la evidencia; una banda ausente no debe interpretarse como kit sin defensa/control.

### C — Presentación / UX

1. **Point of view All:** explicar unión de señales, pico y breadth; su banda puede superar el mejor perfil de lente por separado. No mostrarlo como suma efectiva universal.
2. **Formation-aware:** aclarar que conserva efectos de destinatarios compatibles; no inspecciona la formación. Diferenciar elección de Nature propia de la necesidad de otros aliados/enemigos.
3. **Carrier y Why:** distinguir banda de la contribución vs total guaranteed/best sin banda de producción; mostrar Nature requerida, scope, rare capability y template como motivos del resultado.
4. **Colores/leyendas:** la UI actual diferencia intensidad/color de banda y forma; revisar si el usuario puede distinguir High estratégico de Rare, no evaluado y penalización. Esta auditoría no certifica contraste visual ni propone colores sin una revisión específica.

### D — Funcionalidad futura

1. CC Application completo, con éxito/cobertura/uptime y relación entre aplicación e inmunidades.
2. Referencia secundaria por rol con n y rango; no llamar Exceptional al puesto1 si los thresholds actuales dan Very High.
3. Vista separada Mitigation / Survivability y, si se decide, benchmarks de effective Carrier coherentes entre todos los ninjas.
4. Library badges, leyendas y explicación contextual al llevar un candidato a una formación/build real.

Ninguna solución de estas prioridades se ha implementado. Solo se añaden este informe y su evidencia diagnóstica.

