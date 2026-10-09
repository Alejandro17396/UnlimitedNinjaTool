# CC adaptativo — inventario experimental completo

Política `cc-adaptive-composite-experiment-v4-20261009`; simulación aislada, **no bandas de la aplicación**.

Diagnóstico real: `target\mechanical-cc-calibration-validated-20261009\mechanical-cc-diagnostic.json`; SHA-256 `333134cfd67bb30cad648df05c4009db9e9c94416cdc71701f0ded6b48b1ded1`.
Referencia MAX · FULL_CATALOGUE · percentiles de bandas (0.35, 0.6, 0.8, 0.93).

Una fila por ninja y escenario. Las columnas normalizadas están en [0,1]. Score es la suma ponderada ×100; no probabilidad ni estadísticas finales.
BASE y MAX usan la referencia MAX elegida. Los testigos completos y las contribuciones ponderadas están en el JSON reproducible. DIRECT omite tasa y redistribuye su presupuesto entre características presentes.
Intentos principales describe el foco evaluado dentro de una misma habilidad, conservando cada grupo OR completo. Complemento X registra los intentos independientes restantes; el JSON conserva todas las aplicaciones reales en skill_applications. No implica que la habilidad deje de intentar sus otros efectos.
Una banda de Boost condicional describe capacidad potencial; no certifica un aporte activo ni un mínimo garantizado para cualquier aplicador.

## BASE · A_priorities · Aplicación

| Ninja | Score | Banda experimental | P | R | N | C | I | D | Complemento X | Intentos principales | Tasa media nominal principal | Variante / Nature | Puntos P/R/N/C/I/D/X |
|---|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|---|
| Kamado Nezuko | 77.27 | Very High | 1.000 | 0.719 | 0.723 | 0.640 | 0.672 | 0.500 | 0.365 | 2.000 | 115.000 | SPECIAL / WATER | 30.00/20.14/10.13/7.68/6.72/1.50/1.09 |
| Shikamaru Nara | 73.70 | Very High | 1.000 | 0.606 | 0.723 | 0.640 | 0.744 | 0.500 | 0.000 | 2.000 | 100.000 | SPECIAL / NONE | 30.00/16.96/10.13/7.68/7.44/1.50/0.00 |
| Mitarashi Anko | 71.59 | Very High | 1.000 | 0.533 | 0.723 | 0.640 | 0.737 | 0.500 | 0.000 | 2.000 | 95.000 | SPECIAL / NONE | 30.00/14.92/10.13/7.68/7.37/1.50/0.00 |
| Orochimaru from Boruto | 70.71 | Very High | 1.000 | 0.408 | 0.868 | 0.640 | 0.685 | 0.500 | 0.365 | 3.000 | 90.000 | SPECIAL / NONE | 30.00/11.43/12.16/7.68/6.85/1.50/1.09 |
| Kimono Kurenai | 70.05 | Very High | 1.000 | 0.533 | 0.723 | 0.640 | 0.554 | 0.500 | 0.096 | 2.000 | 95.000 | PUBLISHED_UNSPECIFIED / NONE | 30.00/14.92/10.13/7.68/5.54/1.50/0.29 |
| Pain Animal Path | 68.30 | High | 1.000 | — | 0.373 | 0.640 | 0.272 | 0.500 | — | 1.000 | — | NORMAL / NONE | 43.48/—/7.57/11.13/3.94/2.17/— |
| Indra&Ashura | 67.58 | Very High | 1.000 | 0.408 | 0.723 | 0.640 | 0.685 | 0.500 | 0.000 | 2.000 | 90.000 | SPECIAL / NONE | 30.00/11.43/10.13/7.68/6.85/1.50/0.00 |
| Baryon Naruto | 66.93 | High | 1.000 | 0.408 | 0.723 | 0.640 | 0.620 | 0.500 | 0.000 | 2.000 | 90.000 | PUBLISHED_UNSPECIFIED / NONE | 30.00/11.43/10.13/7.68/6.20/1.50/0.00 |
| Miko Shion | 66.25 | High | 1.000 | 0.606 | 0.373 | 0.640 | 0.489 | 0.500 | 0.000 | 1.000 | 100.000 | PUBLISHED_UNSPECIFIED / NONE | 30.00/16.96/5.23/7.68/4.89/1.50/0.00 |
| Naraka Path Pain | 66.24 | High | 1.000 | 0.606 | 0.373 | 0.640 | 0.449 | 0.500 | 0.128 | 1.000 | 100.000 | PUBLISHED_UNSPECIFIED / NONE | 30.00/16.96/5.23/7.68/4.49/1.50/0.38 |
| Snow Sakura | 65.87 | High | 1.000 | 0.768 | 0.373 | 0.100 | 0.643 | 0.500 | 0.000 | 1.000 | 180.000 | PUBLISHED_UNSPECIFIED / NONE | 30.00/21.51/5.23/1.20/6.43/1.50/0.00 |
| Hotaru | 64.79 | High | 1.000 | — | 0.589 | 0.100 | 0.376 | 0.500 | — | 1.350 | — | NORMAL / NONE | 43.48/—/11.95/1.74/5.44/2.17/— |
| Sasuke (Taka) | 64.25 | High | 1.000 | — | 0.373 | 0.240 | 0.473 | 0.500 | — | 1.000 | — | SPECIAL / NONE | 43.48/—/7.57/4.17/6.85/2.17/— |
| Orochimaru (Akatsuki) | 64.20 | High | 1.000 | 0.408 | 0.373 | 0.640 | 0.727 | 0.500 | 0.365 | 1.000 | 90.000 | SPECIAL / NONE | 30.00/11.43/5.23/7.68/7.27/1.50/1.09 |
| Uzumaki Kushina (Summer) | 64.16 | High | 1.000 | 0.719 | 0.373 | 0.240 | 0.441 | 0.500 | 0.000 | 1.000 | 115.000 | SPECIAL / FIRE | 30.00/20.14/5.23/2.88/4.41/1.50/0.00 |
| Uzumaki Menma | 63.52 | High | 1.000 | 0.408 | 0.373 | 0.640 | 0.659 | 0.500 | 0.365 | 1.000 | 90.000 | SPECIAL / NONE | 30.00/11.43/5.23/7.68/6.59/1.50/1.09 |
| Utakata | 63.38 | High | 1.000 | — | 0.373 | 0.100 | 0.581 | 0.500 | — | 1.000 | — | PUBLISHED_UNSPECIFIED / NONE | 43.48/—/7.57/1.74/8.42/2.17/— |
| Xmas Temari | 63.10 | High | 1.000 | 0.408 | 0.373 | 0.640 | 0.727 | 0.500 | 0.000 | 1.000 | 90.000 | SPECIAL / NONE | 30.00/11.43/5.23/7.68/7.27/1.50/0.00 |
| Uchiha Sarada | 62.95 | Moderate | 1.000 | 0.408 | 0.373 | 0.640 | 0.711 | 0.500 | 0.000 | 1.000 | 90.000 | SPECIAL / NONE | 30.00/11.43/5.23/7.68/7.11/1.50/0.00 |
| Terumi Mei | 62.66 | Moderate | 1.000 | 0.408 | 0.373 | 0.640 | 0.574 | 0.500 | 0.365 | 1.000 | 90.000 | PUBLISHED_UNSPECIFIED / NONE | 30.00/11.43/5.23/7.68/5.74/1.50/1.09 |
| Daiguren Toshiro | 62.65 | Moderate | 1.000 | 0.533 | 0.373 | 0.640 | 0.333 | 0.500 | 0.000 | 1.000 | 95.000 | PUBLISHED_UNSPECIFIED / NONE | 30.00/14.92/5.23/7.68/3.33/1.50/0.00 |
| Summer Pain | 62.42 | Moderate | 1.000 | 0.408 | 0.373 | 0.640 | 0.659 | 0.500 | 0.000 | 1.000 | 90.000 | SPECIAL / NONE | 30.00/11.43/5.23/7.68/6.59/1.50/0.00 |
| Uchiha Hikari | 62.42 | Moderate | 1.000 | 0.408 | 0.373 | 0.640 | 0.659 | 0.500 | 0.000 | 1.000 | 90.000 | SPECIAL / NONE | 30.00/11.43/5.23/7.68/6.59/1.50/0.00 |
| Sakon Ukon | 62.37 | Moderate | 1.000 | 0.606 | 0.373 | 0.240 | 0.581 | 0.500 | 0.000 | 1.000 | 100.000 | PUBLISHED_UNSPECIFIED / NONE | 30.00/16.96/5.23/2.88/5.81/1.50/0.00 |
| Hyakki Sasori | 62.03 | Moderate | 1.000 | 0.408 | 0.373 | 0.640 | 0.620 | 0.500 | 0.000 | 1.000 | 90.000 | NORMAL / NONE | 30.00/11.43/5.23/7.68/6.20/1.50/0.00 |
| Kurotsuchi | 61.93 | Moderate | 1.000 | 0.408 | 0.373 | 0.640 | 0.581 | 0.500 | 0.096 | 1.000 | 90.000 | PUBLISHED_UNSPECIFIED / NONE | 30.00/11.43/5.23/7.68/5.81/1.50/0.29 |
| Warrior Sakura | 61.42 | Moderate | 1.000 | — | 0.373 | 0.100 | 0.445 | 0.500 | — | 1.000 | — | SPECIAL / NONE | 43.48/—/7.57/1.74/6.45/2.17/— |
| Warlord Sakura | 60.97 | Moderate | 1.000 | 0.606 | 0.373 | 0.240 | 0.412 | 0.500 | 0.096 | 1.000 | 100.000 | PUBLISHED_UNSPECIFIED / NONE | 30.00/16.96/5.23/2.88/4.12/1.50/0.29 |
| 6th Mizukage Chojuro | 60.68 | Moderate | 1.000 | 0.408 | 0.373 | 0.640 | 0.376 | 0.500 | 0.365 | 1.000 | 90.000 | PUBLISHED_UNSPECIFIED / NONE | 30.00/11.43/5.23/7.68/3.76/1.50/1.09 |
| Uzumaki Boruto | 60.27 | Moderate | 1.000 | — | 0.373 | 0.100 | 0.366 | 0.500 | — | 1.000 | — | SPECIAL / NONE | 43.48/—/7.57/1.74/5.30/2.17/— |
| Shizuka | 60.00 | Moderate | 1.000 | 0.606 | 0.373 | 0.240 | 0.333 | 0.500 | 0.036 | 1.000 | 100.000 | PUBLISHED_UNSPECIFIED / NONE | 30.00/16.96/5.23/2.88/3.33/1.50/0.11 |
| Uchiha Mikoto | 59.88 | Moderate | 1.000 | 0.408 | 0.373 | 0.640 | 0.376 | 0.500 | 0.096 | 1.000 | 90.000 | PUBLISHED_UNSPECIFIED / NONE | 30.00/11.43/5.23/7.68/3.76/1.50/0.29 |
| Hades | 59.74 | Minor | 1.000 | — | 0.373 | 0.100 | 0.329 | 0.500 | — | 1.000 | — | NORMAL / NONE | 43.48/—/7.57/1.74/4.77/2.17/— |
| Kashin Koji | 59.73 | Minor | 1.000 | — | 0.373 | 0.100 | 0.329 | 0.500 | — | 1.000 | — | SPECIAL / NONE | 43.48/—/7.57/1.74/4.76/2.17/— |
| Hashirama-Madara | 58.84 | Minor | 1.000 | 0.295 | 0.723 | 0.370 | 0.452 | 0.500 | 0.000 | 2.000 | 85.000 | SPECIAL / NONE | 30.00/8.25/10.13/4.44/4.52/1.50/0.00 |
| 1-Tail Gaara | 58.72 | Minor | 1.000 | 0.408 | 0.373 | 0.640 | 0.289 | 0.500 | 0.000 | 1.000 | 90.000 | PUBLISHED_UNSPECIFIED / NONE | 30.00/11.43/5.23/7.68/2.89/1.50/0.00 |
| Hyūga Neji | 57.75 | Minor | 1.000 | 0.408 | 0.373 | 0.240 | 0.643 | 0.500 | 0.096 | 1.000 | 90.000 | SPECIAL / NONE | 30.00/11.43/5.23/2.88/6.43/1.50/0.29 |
| Mitsuki | 57.61 | Minor | 1.000 | 0.279 | 0.373 | 0.640 | 0.512 | 0.500 | 0.096 | 1.000 | 80.000 | PUBLISHED_UNSPECIFIED / NONE | 30.00/7.80/5.23/7.68/5.12/1.50/0.29 |
| Sage Dragon Kabuto | 57.22 | Minor | 1.000 | 0.279 | 0.373 | 0.640 | 0.472 | 0.500 | 0.096 | 1.000 | 80.000 | PUBLISHED_UNSPECIFIED / NONE | 30.00/7.80/5.23/7.68/4.72/1.50/0.29 |
| Urashiki Ōtsutsuki | 56.60 | Minor | 1.000 | 0.533 | 0.373 | 0.100 | 0.376 | 0.500 | 0.000 | 1.000 | 95.000 | NORMAL / NONE | 30.00/14.92/5.23/1.20/3.76/1.50/0.00 |
| Cursed Tayuya | 56.35 | Minor | 1.000 | 0.279 | 0.373 | 0.640 | 0.414 | 0.500 | 0.000 | 1.000 | 80.000 | PUBLISHED_UNSPECIFIED / NONE | 30.00/7.80/5.23/7.68/4.14/1.50/0.00 |
| Reanimated Hidan | 40.42 | Minor | 0.000 | 0.533 | 0.723 | 0.640 | 0.620 | 0.500 | 0.000 | 2.000 | 95.000 | PUBLISHED_UNSPECIFIED / NONE | 0.00/14.92/10.13/7.68/6.20/1.50/0.00 |
| Christmas Mito | 36.15 | Minor | 0.000 | 0.687 | 0.373 | 0.240 | 0.620 | 0.500 | 0.365 | 1.000 | 110.000 | NORMAL / NONE | 0.00/19.25/5.23/2.88/6.20/1.50/1.09 |
| Uzumaki Naruko | 34.20 | Minor | 0.000 | 0.687 | 0.373 | 0.240 | 0.535 | 0.500 | 0.000 | 1.000 | 110.000 | PUBLISHED_UNSPECIFIED / NONE | 0.00/19.25/5.23/2.88/5.35/1.50/0.00 |
| Yugao Uzuki | 31.18 | Minor | 0.000 | 0.408 | 0.373 | 0.640 | 0.535 | 0.500 | 0.000 | 1.000 | 90.000 | PUBLISHED_UNSPECIFIED / NONE | 0.00/11.43/5.23/7.68/5.35/1.50/0.00 |
| Armored Jiraiya | 29.59 | Minor | 0.000 | 0.408 | 0.373 | 0.640 | 0.376 | 0.500 | 0.000 | 1.000 | 90.000 | PUBLISHED_UNSPECIFIED / NONE | 0.00/11.43/5.23/7.68/3.76/1.50/0.00 |
| 4-Tail Roshi | 29.59 | Minor | 0.000 | 0.606 | 0.373 | 0.240 | 0.302 | 0.500 | 0.000 | 1.000 | 100.000 | NORMAL / NONE | 0.00/16.96/5.23/2.88/3.02/1.50/0.00 |

### BASE · A_priorities · Potenciación

| Ninja | Score | Banda experimental | Magnitud normalizada | Cobertura normalizada | Disponibilidad | Puntos locales / compatibles | Condicional | Receptores elegibles | Puntos M/C/A |
|---|---:|---|---:|---:|---:|---:|---|---:|---|
| Hayate&Yugao | 63.37 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 45.98/10.39/7.00 |
| Hinata the Last | 63.37 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 45.98/10.39/7.00 |
| Hiruko Sasori | 63.37 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 45.98/10.39/7.00 |
| Human Path Pain | 63.37 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 45.98/10.39/7.00 |
| Karin (Guyver) | 63.37 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 45.98/10.39/7.00 |
| Kawaki | 63.37 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 45.98/10.39/7.00 |
| Kyūbi Minato | 63.37 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 45.98/10.39/7.00 |
| Legend Madara | 63.37 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 45.98/10.39/7.00 |
| Might Gai (Gate of Death) | 63.37 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 45.98/10.39/7.00 |
| Naruto (6-tails mode) | 63.37 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 45.98/10.39/7.00 |
| Pain Animal Path | 63.37 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 45.98/10.39/7.00 |
| Reanimated Deidara | 63.37 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 45.98/10.39/7.00 |
| Snow Sakura | 63.37 | High | 0.613 | 0.577 | 1.000 | 30 | No | 38/38 | 45.98/10.39/7.00 |
| Tsunade-Sakura (Summer) | 63.37 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 45.98/10.39/7.00 |
| Ōtsutsuki Isshiki | 63.37 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 45.98/10.39/7.00 |
| Uzumaki Naruko | 61.78 | Moderate | 0.613 | 0.489 | 1.000 | 30 | No | 21/38 | 45.98/8.80/7.00 |
| 6th Mizukage Chojuro | 59.35 | Moderate | 0.613 | 0.354 | 1.000 | 30 | Sí; no certifica mínimo incondicional | 38/38 | 45.98/6.37/7.00 |
| Otsutsuki Jigen | 51.38 | Moderate | 0.613 | 0.300 | 0.000 | 30 | Sí; no certifica mínimo incondicional | 37/39 | 45.98/5.40/0.00 |
| 5-tail Han | 47.20 | Moderate | 0.398 | 0.577 | 1.000 | 25 | No | 39/39 | 29.82/10.39/7.00 |
| Kamado Nezuko | 47.20 | Moderate | 0.398 | 0.577 | 1.000 | 25 | No | 38/38 | 29.82/10.39/7.00 |
| Natsu Dragneel | 47.20 | Moderate | 0.398 | 0.577 | 1.000 | 25 | No | 39/39 | 29.82/10.39/7.00 |
| Uzumaki Kushina (Summer) | 47.20 | Moderate | 0.398 | 0.577 | 1.000 | 25 | No | 38/38 | 29.82/10.39/7.00 |
| Warrior Sakura | 47.20 | Moderate | 0.398 | 0.577 | 1.000 | 25 | No | 39/39 | 29.82/10.39/7.00 |
| Uchiha Mikoto | 40.45 | Minor | 0.325 | 0.506 | 1.000 | 20 | No | 28/38 | 24.35/9.10/7.00 |
| Hyakki Sasori | 36.89 | Minor | 0.325 | 0.308 | 1.000 | 20 | Sí; no certifica mínimo incondicional | 37/38 | 24.35/5.54/7.00 |
| Cyber Naruto | 34.63 | Minor | 0.248 | 0.501 | 1.000 | 15 | No | 28/39 | 18.61/9.03/7.00 |
| Christmas Mito | 31.98 | Minor | 0.248 | 0.354 | 1.000 | 15 | Sí; no certifica mínimo incondicional | 38/38 | 18.61/6.37/7.00 |
| Gekko Hayate | 31.01 | Minor | 0.248 | 0.300 | 1.000 | 15 | Sí; no certifica mínimo incondicional | 37/39 | 18.61/5.40/7.00 |
| Cursed Tayuya | 30.92 | Minor | 0.248 | 0.295 | 1.000 | 15 | Sí; no certifica mínimo incondicional | 36/38 | 18.61/5.31/7.00 |
| Hinata (Soccer Star) | 21.76 | Minor | 0.126 | 0.293 | 1.000 | 5 | Sí; no certifica mínimo incondicional | 39/39 | 9.48/5.28/7.00 |

## BASE · B_breadth · Aplicación

| Ninja | Score | Banda experimental | P | R | N | C | I | D | Complemento X | Intentos principales | Tasa media nominal principal | Variante / Nature | Puntos P/R/N/C/I/D/X |
|---|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|---|
| Kamado Nezuko | 76.70 | Very High | 1.000 | 0.719 | 0.723 | 0.640 | 0.672 | 0.500 | 0.365 | 2.000 | 115.000 | SPECIAL / WATER | 28.00/17.27/13.02/9.60/6.72/1.00/1.09 |
| Shikamaru Nara | 73.59 | Very High | 1.000 | 0.606 | 0.723 | 0.640 | 0.744 | 0.500 | 0.000 | 2.000 | 100.000 | SPECIAL / NONE | 28.00/14.53/13.02/9.60/7.44/1.00/0.00 |
| Orochimaru from Boruto | 71.97 | Very High | 1.000 | 0.408 | 0.868 | 0.640 | 0.685 | 0.500 | 0.365 | 3.000 | 90.000 | SPECIAL / NONE | 28.00/9.79/15.63/9.60/6.85/1.00/1.09 |
| Mitarashi Anko | 71.78 | Very High | 1.000 | 0.533 | 0.723 | 0.640 | 0.737 | 0.500 | 0.000 | 2.000 | 95.000 | SPECIAL / NONE | 28.00/12.79/13.02/9.60/7.37/1.00/0.00 |
| Kimono Kurenai | 70.24 | Very High | 1.000 | 0.533 | 0.723 | 0.640 | 0.554 | 0.500 | 0.096 | 2.000 | 95.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/12.79/13.02/9.60/5.54/1.00/0.29 |
| Indra&Ashura | 68.27 | Very High | 1.000 | 0.408 | 0.723 | 0.640 | 0.685 | 0.500 | 0.000 | 2.000 | 90.000 | SPECIAL / NONE | 28.00/9.79/13.02/9.60/6.85/1.00/0.00 |
| Baryon Naruto | 67.61 | Very High | 1.000 | 0.408 | 0.723 | 0.640 | 0.620 | 0.500 | 0.000 | 2.000 | 90.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/9.79/13.02/9.60/6.20/1.00/0.00 |
| Pain Animal Path | 65.80 | High | 1.000 | — | 0.373 | 0.640 | 0.272 | 0.500 | — | 1.000 | — | NORMAL / NONE | 38.36/—/9.21/13.15/3.72/1.37/— |
| Miko Shion | 64.74 | High | 1.000 | 0.606 | 0.373 | 0.640 | 0.489 | 0.500 | 0.000 | 1.000 | 100.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/14.53/6.72/9.60/4.89/1.00/0.00 |
| Naraka Path Pain | 64.73 | High | 1.000 | 0.606 | 0.373 | 0.640 | 0.449 | 0.500 | 0.128 | 1.000 | 100.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/14.53/6.72/9.60/4.49/1.00/0.38 |
| Orochimaru (Akatsuki) | 63.48 | High | 1.000 | 0.408 | 0.373 | 0.640 | 0.727 | 0.500 | 0.365 | 1.000 | 90.000 | SPECIAL / NONE | 28.00/9.79/6.72/9.60/7.27/1.00/1.09 |
| Uzumaki Menma | 62.80 | High | 1.000 | 0.408 | 0.373 | 0.640 | 0.659 | 0.500 | 0.365 | 1.000 | 90.000 | SPECIAL / NONE | 28.00/9.79/6.72/9.60/6.59/1.00/1.09 |
| Xmas Temari | 62.39 | High | 1.000 | 0.408 | 0.373 | 0.640 | 0.727 | 0.500 | 0.000 | 1.000 | 90.000 | SPECIAL / NONE | 28.00/9.79/6.72/9.60/7.27/1.00/0.00 |
| Uchiha Sarada | 62.23 | High | 1.000 | 0.408 | 0.373 | 0.640 | 0.711 | 0.500 | 0.000 | 1.000 | 90.000 | SPECIAL / NONE | 28.00/9.79/6.72/9.60/7.11/1.00/0.00 |
| Snow Sakura | 62.09 | High | 1.000 | 0.768 | 0.373 | 0.100 | 0.643 | 0.500 | 0.000 | 1.000 | 180.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/18.44/6.72/1.50/6.43/1.00/0.00 |
| Terumi Mei | 61.94 | High | 1.000 | 0.408 | 0.373 | 0.640 | 0.574 | 0.500 | 0.365 | 1.000 | 90.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/9.79/6.72/9.60/5.74/1.00/1.09 |
| Summer Pain | 61.70 | High | 1.000 | 0.408 | 0.373 | 0.640 | 0.659 | 0.500 | 0.000 | 1.000 | 90.000 | SPECIAL / NONE | 28.00/9.79/6.72/9.60/6.59/1.00/0.00 |
| Uchiha Hikari | 61.70 | High | 1.000 | 0.408 | 0.373 | 0.640 | 0.659 | 0.500 | 0.000 | 1.000 | 90.000 | SPECIAL / NONE | 28.00/9.79/6.72/9.60/6.59/1.00/0.00 |
| Hotaru | 61.45 | Moderate | 1.000 | — | 0.589 | 0.100 | 0.376 | 0.500 | — | 1.350 | — | NORMAL / NONE | 38.36/—/14.52/2.05/5.15/1.37/— |
| Daiguren Toshiro | 61.44 | Moderate | 1.000 | 0.533 | 0.373 | 0.640 | 0.333 | 0.500 | 0.000 | 1.000 | 95.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/12.79/6.72/9.60/3.33/1.00/0.00 |
| Hyakki Sasori | 61.31 | Moderate | 1.000 | 0.408 | 0.373 | 0.640 | 0.620 | 0.500 | 0.000 | 1.000 | 90.000 | NORMAL / NONE | 28.00/9.79/6.72/9.60/6.20/1.00/0.00 |
| Kurotsuchi | 61.21 | Moderate | 1.000 | 0.408 | 0.373 | 0.640 | 0.581 | 0.500 | 0.096 | 1.000 | 90.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/9.79/6.72/9.60/5.81/1.00/0.29 |
| Uzumaki Kushina (Summer) | 60.99 | Moderate | 1.000 | 0.719 | 0.373 | 0.240 | 0.441 | 0.500 | 0.000 | 1.000 | 115.000 | SPECIAL / FIRE | 28.00/17.27/6.72/3.60/4.41/1.00/0.00 |
| Sasuke (Taka) | 60.34 | Moderate | 1.000 | — | 0.373 | 0.240 | 0.473 | 0.500 | — | 1.000 | — | SPECIAL / NONE | 38.36/—/9.21/4.93/6.48/1.37/— |
| 6th Mizukage Chojuro | 59.96 | Moderate | 1.000 | 0.408 | 0.373 | 0.640 | 0.376 | 0.500 | 0.365 | 1.000 | 90.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/9.79/6.72/9.60/3.76/1.00/1.09 |
| Sakon Ukon | 59.66 | Moderate | 1.000 | 0.606 | 0.373 | 0.240 | 0.581 | 0.500 | 0.000 | 1.000 | 100.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/14.53/6.72/3.60/5.81/1.00/0.00 |
| Hashirama-Madara | 59.16 | Moderate | 1.000 | 0.295 | 0.723 | 0.370 | 0.452 | 0.500 | 0.000 | 2.000 | 85.000 | SPECIAL / NONE | 28.00/7.07/13.02/5.55/4.52/1.00/0.00 |
| Uchiha Mikoto | 59.16 | Moderate | 1.000 | 0.408 | 0.373 | 0.640 | 0.376 | 0.500 | 0.096 | 1.000 | 90.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/9.79/6.72/9.60/3.76/1.00/0.29 |
| Utakata | 58.94 | Moderate | 1.000 | — | 0.373 | 0.100 | 0.581 | 0.500 | — | 1.000 | — | PUBLISHED_UNSPECIFIED / NONE | 38.36/—/9.21/2.05/7.96/1.37/— |
| Warlord Sakura | 58.26 | Moderate | 1.000 | 0.606 | 0.373 | 0.240 | 0.412 | 0.500 | 0.096 | 1.000 | 100.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/14.53/6.72/3.60/4.12/1.00/0.29 |
| 1-Tail Gaara | 58.00 | Moderate | 1.000 | 0.408 | 0.373 | 0.640 | 0.289 | 0.500 | 0.000 | 1.000 | 90.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/9.79/6.72/9.60/2.89/1.00/0.00 |
| Mitsuki | 57.41 | Minor | 1.000 | 0.279 | 0.373 | 0.640 | 0.512 | 0.500 | 0.096 | 1.000 | 80.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/6.68/6.72/9.60/5.12/1.00/0.29 |
| Shizuka | 57.29 | Minor | 1.000 | 0.606 | 0.373 | 0.240 | 0.333 | 0.500 | 0.036 | 1.000 | 100.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/14.53/6.72/3.60/3.33/1.00/0.11 |
| Warrior Sakura | 57.08 | Minor | 1.000 | — | 0.373 | 0.100 | 0.445 | 0.500 | — | 1.000 | — | SPECIAL / NONE | 38.36/—/9.21/2.05/6.10/1.37/— |
| Sage Dragon Kabuto | 57.02 | Minor | 1.000 | 0.279 | 0.373 | 0.640 | 0.472 | 0.500 | 0.096 | 1.000 | 80.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/6.68/6.72/9.60/4.72/1.00/0.29 |
| Cursed Tayuya | 56.15 | Minor | 1.000 | 0.279 | 0.373 | 0.640 | 0.414 | 0.500 | 0.000 | 1.000 | 80.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/6.68/6.72/9.60/4.14/1.00/0.00 |
| Uzumaki Boruto | 56.00 | Minor | 1.000 | — | 0.373 | 0.100 | 0.366 | 0.500 | — | 1.000 | — | SPECIAL / NONE | 38.36/—/9.21/2.05/5.01/1.37/— |
| Hyūga Neji | 55.83 | Minor | 1.000 | 0.408 | 0.373 | 0.240 | 0.643 | 0.500 | 0.096 | 1.000 | 90.000 | SPECIAL / NONE | 28.00/9.79/6.72/3.60/6.43/1.00/0.29 |
| Hades | 55.50 | Minor | 1.000 | — | 0.373 | 0.100 | 0.329 | 0.500 | — | 1.000 | — | NORMAL / NONE | 38.36/—/9.21/2.05/4.51/1.37/— |
| Kashin Koji | 55.49 | Minor | 1.000 | — | 0.373 | 0.100 | 0.329 | 0.500 | — | 1.000 | — | SPECIAL / NONE | 38.36/—/9.21/2.05/4.50/1.37/— |
| Urashiki Ōtsutsuki | 53.76 | Minor | 1.000 | 0.533 | 0.373 | 0.100 | 0.376 | 0.500 | 0.000 | 1.000 | 95.000 | NORMAL / NONE | 28.00/12.79/6.72/1.50/3.76/1.00/0.00 |
| Reanimated Hidan | 42.61 | Minor | 0.000 | 0.533 | 0.723 | 0.640 | 0.620 | 0.500 | 0.000 | 2.000 | 95.000 | PUBLISHED_UNSPECIFIED / NONE | 0.00/12.79/13.02/9.60/6.20/1.00/0.00 |
| Christmas Mito | 35.11 | Minor | 0.000 | 0.687 | 0.373 | 0.240 | 0.620 | 0.500 | 0.365 | 1.000 | 110.000 | NORMAL / NONE | 0.00/16.50/6.72/3.60/6.20/1.00/1.09 |
| Uzumaki Naruko | 33.16 | Minor | 0.000 | 0.687 | 0.373 | 0.240 | 0.535 | 0.500 | 0.000 | 1.000 | 110.000 | PUBLISHED_UNSPECIFIED / NONE | 0.00/16.50/6.72/3.60/5.35/1.00/0.00 |
| Yugao Uzuki | 32.46 | Minor | 0.000 | 0.408 | 0.373 | 0.640 | 0.535 | 0.500 | 0.000 | 1.000 | 90.000 | PUBLISHED_UNSPECIFIED / NONE | 0.00/9.79/6.72/9.60/5.35/1.00/0.00 |
| Armored Jiraiya | 30.87 | Minor | 0.000 | 0.408 | 0.373 | 0.640 | 0.376 | 0.500 | 0.000 | 1.000 | 90.000 | PUBLISHED_UNSPECIFIED / NONE | 0.00/9.79/6.72/9.60/3.76/1.00/0.00 |
| 4-Tail Roshi | 28.88 | Minor | 0.000 | 0.606 | 0.373 | 0.240 | 0.302 | 0.500 | 0.000 | 1.000 | 100.000 | NORMAL / NONE | 0.00/14.53/6.72/3.60/3.02/1.00/0.00 |

### BASE · B_breadth · Potenciación

| Ninja | Score | Banda experimental | Magnitud normalizada | Cobertura normalizada | Disponibilidad | Puntos locales / compatibles | Condicional | Receptores elegibles | Puntos M/C/A |
|---|---:|---|---:|---:|---:|---:|---|---:|---|
| Hayate&Yugao | 64.27 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 39.85/14.43/10.00 |
| Hinata the Last | 64.27 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 39.85/14.43/10.00 |
| Hiruko Sasori | 64.27 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 39.85/14.43/10.00 |
| Human Path Pain | 64.27 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 39.85/14.43/10.00 |
| Karin (Guyver) | 64.27 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 39.85/14.43/10.00 |
| Kawaki | 64.27 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 39.85/14.43/10.00 |
| Kyūbi Minato | 64.27 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 39.85/14.43/10.00 |
| Legend Madara | 64.27 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 39.85/14.43/10.00 |
| Might Gai (Gate of Death) | 64.27 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 39.85/14.43/10.00 |
| Naruto (6-tails mode) | 64.27 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 39.85/14.43/10.00 |
| Pain Animal Path | 64.27 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 39.85/14.43/10.00 |
| Reanimated Deidara | 64.27 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 39.85/14.43/10.00 |
| Snow Sakura | 64.27 | High | 0.613 | 0.577 | 1.000 | 30 | No | 38/38 | 39.85/14.43/10.00 |
| Tsunade-Sakura (Summer) | 64.27 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 39.85/14.43/10.00 |
| Ōtsutsuki Isshiki | 64.27 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 39.85/14.43/10.00 |
| Uzumaki Naruko | 62.07 | Moderate | 0.613 | 0.489 | 1.000 | 30 | No | 21/38 | 39.85/12.22/10.00 |
| 6th Mizukage Chojuro | 58.70 | Moderate | 0.613 | 0.354 | 1.000 | 30 | Sí; no certifica mínimo incondicional | 38/38 | 39.85/8.85/10.00 |
| 5-tail Han | 50.27 | Moderate | 0.398 | 0.577 | 1.000 | 25 | No | 39/39 | 25.84/14.43/10.00 |
| Kamado Nezuko | 50.27 | Moderate | 0.398 | 0.577 | 1.000 | 25 | No | 38/38 | 25.84/14.43/10.00 |
| Natsu Dragneel | 50.27 | Moderate | 0.398 | 0.577 | 1.000 | 25 | No | 39/39 | 25.84/14.43/10.00 |
| Uzumaki Kushina (Summer) | 50.27 | Moderate | 0.398 | 0.577 | 1.000 | 25 | No | 38/38 | 25.84/14.43/10.00 |
| Warrior Sakura | 50.27 | Moderate | 0.398 | 0.577 | 1.000 | 25 | No | 39/39 | 25.84/14.43/10.00 |
| Otsutsuki Jigen | 47.35 | Minor | 0.613 | 0.300 | 0.000 | 30 | Sí; no certifica mínimo incondicional | 37/39 | 39.85/7.50/0.00 |
| Uchiha Mikoto | 43.74 | Minor | 0.325 | 0.506 | 1.000 | 20 | No | 28/38 | 21.10/12.64/10.00 |
| Hyakki Sasori | 38.79 | Minor | 0.325 | 0.308 | 1.000 | 20 | Sí; no certifica mínimo incondicional | 37/38 | 21.10/7.69/10.00 |
| Cyber Naruto | 38.66 | Minor | 0.248 | 0.501 | 1.000 | 15 | No | 28/39 | 16.13/12.53/10.00 |
| Christmas Mito | 34.98 | Minor | 0.248 | 0.354 | 1.000 | 15 | Sí; no certifica mínimo incondicional | 38/38 | 16.13/8.85/10.00 |
| Gekko Hayate | 33.63 | Minor | 0.248 | 0.300 | 1.000 | 15 | Sí; no certifica mínimo incondicional | 37/39 | 16.13/7.50/10.00 |
| Cursed Tayuya | 33.51 | Minor | 0.248 | 0.295 | 1.000 | 15 | Sí; no certifica mínimo incondicional | 36/38 | 16.13/7.38/10.00 |
| Hinata (Soccer Star) | 25.55 | Minor | 0.126 | 0.293 | 1.000 | 5 | Sí; no certifica mínimo incondicional | 39/39 | 8.21/7.33/10.00 |

## BASE · C_opening · Aplicación

| Ninja | Score | Banda experimental | P | R | N | C | I | D | Complemento X | Intentos principales | Tasa media nominal principal | Variante / Nature | Puntos P/R/N/C/I/D/X |
|---|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|---|
| Kamado Nezuko | 76.47 | Very High | 1.000 | 0.719 | 0.723 | 0.640 | 0.672 | 0.500 | 0.365 | 2.000 | 115.000 | SPECIAL / WATER | 28.00/18.71/9.40/7.68/10.08/1.50/1.09 |
| Shikamaru Nara | 73.49 | Very High | 1.000 | 0.606 | 0.723 | 0.640 | 0.744 | 0.500 | 0.000 | 2.000 | 100.000 | SPECIAL / NONE | 28.00/15.75/9.40/7.68/11.16/1.50/0.00 |
| Mitarashi Anko | 71.49 | Very High | 1.000 | 0.533 | 0.723 | 0.640 | 0.737 | 0.500 | 0.000 | 2.000 | 95.000 | SPECIAL / NONE | 28.00/13.85/9.40/7.68/11.06/1.50/0.00 |
| Orochimaru from Boruto | 70.45 | Very High | 1.000 | 0.408 | 0.868 | 0.640 | 0.685 | 0.500 | 0.365 | 3.000 | 90.000 | SPECIAL / NONE | 28.00/10.61/11.29/7.68/10.28/1.50/1.09 |
| Kimono Kurenai | 69.03 | Very High | 1.000 | 0.533 | 0.723 | 0.640 | 0.554 | 0.500 | 0.096 | 2.000 | 95.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/13.85/9.40/7.68/8.31/1.50/0.29 |
| Indra&Ashura | 67.47 | Very High | 1.000 | 0.408 | 0.723 | 0.640 | 0.685 | 0.500 | 0.000 | 2.000 | 90.000 | SPECIAL / NONE | 28.00/10.61/9.40/7.68/10.28/1.50/0.00 |
| Baryon Naruto | 66.49 | Very High | 1.000 | 0.408 | 0.723 | 0.640 | 0.620 | 0.500 | 0.000 | 2.000 | 90.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/10.61/9.40/7.68/9.30/1.50/0.00 |
| Snow Sakura | 65.17 | High | 1.000 | 0.768 | 0.373 | 0.100 | 0.643 | 0.500 | 0.000 | 1.000 | 180.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/19.98/4.85/1.20/9.64/1.50/0.00 |
| Miko Shion | 65.11 | High | 1.000 | 0.606 | 0.373 | 0.640 | 0.489 | 0.500 | 0.000 | 1.000 | 100.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/15.75/4.85/7.68/7.33/1.50/0.00 |
| Pain Animal Path | 64.94 | High | 1.000 | — | 0.373 | 0.640 | 0.272 | 0.500 | — | 1.000 | — | NORMAL / NONE | 39.44/—/6.84/10.82/5.74/2.11/— |
| Naraka Path Pain | 64.90 | High | 1.000 | 0.606 | 0.373 | 0.640 | 0.449 | 0.500 | 0.128 | 1.000 | 100.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/15.75/4.85/7.68/6.74/1.50/0.38 |
| Orochimaru (Akatsuki) | 64.65 | High | 1.000 | 0.408 | 0.373 | 0.640 | 0.727 | 0.500 | 0.365 | 1.000 | 90.000 | SPECIAL / NONE | 28.00/10.61/4.85/7.68/10.91/1.50/1.09 |
| Uzumaki Menma | 63.62 | High | 1.000 | 0.408 | 0.373 | 0.640 | 0.659 | 0.500 | 0.365 | 1.000 | 90.000 | SPECIAL / NONE | 28.00/10.61/4.85/7.68/9.88/1.50/1.09 |
| Xmas Temari | 63.55 | High | 1.000 | 0.408 | 0.373 | 0.640 | 0.727 | 0.500 | 0.000 | 1.000 | 90.000 | SPECIAL / NONE | 28.00/10.61/4.85/7.68/10.91/1.50/0.00 |
| Uchiha Sarada | 63.31 | High | 1.000 | 0.408 | 0.373 | 0.640 | 0.711 | 0.500 | 0.000 | 1.000 | 90.000 | SPECIAL / NONE | 28.00/10.61/4.85/7.68/10.67/1.50/0.00 |
| Uzumaki Kushina (Summer) | 62.55 | High | 1.000 | 0.719 | 0.373 | 0.240 | 0.441 | 0.500 | 0.000 | 1.000 | 115.000 | SPECIAL / FIRE | 28.00/18.71/4.85/2.88/6.61/1.50/0.00 |
| Summer Pain | 62.53 | High | 1.000 | 0.408 | 0.373 | 0.640 | 0.659 | 0.500 | 0.000 | 1.000 | 90.000 | SPECIAL / NONE | 28.00/10.61/4.85/7.68/9.88/1.50/0.00 |
| Uchiha Hikari | 62.53 | High | 1.000 | 0.408 | 0.373 | 0.640 | 0.659 | 0.500 | 0.000 | 1.000 | 90.000 | SPECIAL / NONE | 28.00/10.61/4.85/7.68/9.88/1.50/0.00 |
| Sasuke (Taka) | 62.43 | Moderate | 1.000 | — | 0.373 | 0.240 | 0.473 | 0.500 | — | 1.000 | — | SPECIAL / NONE | 39.44/—/6.84/4.06/9.99/2.11/— |
| Utakata | 62.35 | Moderate | 1.000 | — | 0.373 | 0.100 | 0.581 | 0.500 | — | 1.000 | — | PUBLISHED_UNSPECIFIED / NONE | 39.44/—/6.84/1.69/12.27/2.11/— |
| Terumi Mei | 62.34 | Moderate | 1.000 | 0.408 | 0.373 | 0.640 | 0.574 | 0.500 | 0.365 | 1.000 | 90.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/10.61/4.85/7.68/8.60/1.50/1.09 |
| Hotaru | 61.96 | Moderate | 1.000 | — | 0.589 | 0.100 | 0.376 | 0.500 | — | 1.350 | — | NORMAL / NONE | 39.44/—/10.78/1.69/7.94/2.11/— |
| Hyakki Sasori | 61.94 | Moderate | 1.000 | 0.408 | 0.373 | 0.640 | 0.620 | 0.500 | 0.000 | 1.000 | 90.000 | NORMAL / NONE | 28.00/10.61/4.85/7.68/9.30/1.50/0.00 |
| Sakon Ukon | 61.69 | Moderate | 1.000 | 0.606 | 0.373 | 0.240 | 0.581 | 0.500 | 0.000 | 1.000 | 100.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/15.75/4.85/2.88/8.71/1.50/0.00 |
| Kurotsuchi | 61.64 | Moderate | 1.000 | 0.408 | 0.373 | 0.640 | 0.581 | 0.500 | 0.096 | 1.000 | 90.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/10.61/4.85/7.68/8.71/1.50/0.29 |
| Daiguren Toshiro | 60.88 | Moderate | 1.000 | 0.533 | 0.373 | 0.640 | 0.333 | 0.500 | 0.000 | 1.000 | 95.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/13.85/4.85/7.68/4.99/1.50/0.00 |
| Warrior Sakura | 59.48 | Moderate | 1.000 | — | 0.373 | 0.100 | 0.445 | 0.500 | — | 1.000 | — | SPECIAL / NONE | 39.44/—/6.84/1.69/9.40/2.11/— |
| Warlord Sakura | 59.44 | Moderate | 1.000 | 0.606 | 0.373 | 0.240 | 0.412 | 0.500 | 0.096 | 1.000 | 100.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/15.75/4.85/2.88/6.18/1.50/0.29 |
| 6th Mizukage Chojuro | 59.37 | Moderate | 1.000 | 0.408 | 0.373 | 0.640 | 0.376 | 0.500 | 0.365 | 1.000 | 90.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/10.61/4.85/7.68/5.63/1.50/1.09 |
| Uchiha Mikoto | 58.57 | Moderate | 1.000 | 0.408 | 0.373 | 0.640 | 0.376 | 0.500 | 0.096 | 1.000 | 90.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/10.61/4.85/7.68/5.63/1.50/0.29 |
| Shizuka | 58.08 | Moderate | 1.000 | 0.606 | 0.373 | 0.240 | 0.333 | 0.500 | 0.036 | 1.000 | 100.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/15.75/4.85/2.88/4.99/1.50/0.11 |
| Uzumaki Boruto | 57.80 | Moderate | 1.000 | — | 0.373 | 0.100 | 0.366 | 0.500 | — | 1.000 | — | SPECIAL / NONE | 39.44/—/6.84/1.69/7.73/2.11/— |
| Hashirama-Madara | 57.78 | Minor | 1.000 | 0.295 | 0.723 | 0.370 | 0.452 | 0.500 | 0.000 | 2.000 | 85.000 | SPECIAL / NONE | 28.00/7.66/9.40/4.44/6.78/1.50/0.00 |
| Hyūga Neji | 57.77 | Minor | 1.000 | 0.408 | 0.373 | 0.240 | 0.643 | 0.500 | 0.096 | 1.000 | 90.000 | SPECIAL / NONE | 28.00/10.61/4.85/2.88/9.64/1.50/0.29 |
| Mitsuki | 57.24 | Minor | 1.000 | 0.279 | 0.373 | 0.640 | 0.512 | 0.500 | 0.096 | 1.000 | 80.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/7.24/4.85/7.68/7.68/1.50/0.29 |
| Hades | 57.03 | Minor | 1.000 | — | 0.373 | 0.100 | 0.329 | 0.500 | — | 1.000 | — | NORMAL / NONE | 39.44/—/6.84/1.69/6.96/2.11/— |
| Kashin Koji | 57.02 | Minor | 1.000 | — | 0.373 | 0.100 | 0.329 | 0.500 | — | 1.000 | — | SPECIAL / NONE | 39.44/—/6.84/1.69/6.94/2.11/— |
| 1-Tail Gaara | 56.98 | Minor | 1.000 | 0.408 | 0.373 | 0.640 | 0.289 | 0.500 | 0.000 | 1.000 | 90.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/10.61/4.85/7.68/4.34/1.50/0.00 |
| Sage Dragon Kabuto | 56.65 | Minor | 1.000 | 0.279 | 0.373 | 0.640 | 0.472 | 0.500 | 0.096 | 1.000 | 80.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/7.24/4.85/7.68/7.08/1.50/0.29 |
| Cursed Tayuya | 55.49 | Minor | 1.000 | 0.279 | 0.373 | 0.640 | 0.414 | 0.500 | 0.000 | 1.000 | 80.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/7.24/4.85/7.68/6.22/1.50/0.00 |
| Urashiki Ōtsutsuki | 55.04 | Minor | 1.000 | 0.533 | 0.373 | 0.100 | 0.376 | 0.500 | 0.000 | 1.000 | 95.000 | NORMAL / NONE | 28.00/13.85/4.85/1.20/5.63/1.50/0.00 |
| Reanimated Hidan | 41.73 | Minor | 0.000 | 0.533 | 0.723 | 0.640 | 0.620 | 0.500 | 0.000 | 2.000 | 95.000 | PUBLISHED_UNSPECIFIED / NONE | 0.00/13.85/9.40/7.68/9.30/1.50/0.00 |
| Christmas Mito | 37.50 | Minor | 0.000 | 0.687 | 0.373 | 0.240 | 0.620 | 0.500 | 0.365 | 1.000 | 110.000 | NORMAL / NONE | 0.00/17.87/4.85/2.88/9.30/1.50/1.09 |
| Uzumaki Naruko | 35.12 | Minor | 0.000 | 0.687 | 0.373 | 0.240 | 0.535 | 0.500 | 0.000 | 1.000 | 110.000 | PUBLISHED_UNSPECIFIED / NONE | 0.00/17.87/4.85/2.88/8.02/1.50/0.00 |
| Yugao Uzuki | 32.66 | Minor | 0.000 | 0.408 | 0.373 | 0.640 | 0.535 | 0.500 | 0.000 | 1.000 | 90.000 | PUBLISHED_UNSPECIFIED / NONE | 0.00/10.61/4.85/7.68/8.02/1.50/0.00 |
| Armored Jiraiya | 30.28 | Minor | 0.000 | 0.408 | 0.373 | 0.640 | 0.376 | 0.500 | 0.000 | 1.000 | 90.000 | PUBLISHED_UNSPECIFIED / NONE | 0.00/10.61/4.85/7.68/5.63/1.50/0.00 |
| 4-Tail Roshi | 29.52 | Minor | 0.000 | 0.606 | 0.373 | 0.240 | 0.302 | 0.500 | 0.000 | 1.000 | 100.000 | NORMAL / NONE | 0.00/15.75/4.85/2.88/4.54/1.50/0.00 |

### BASE · C_opening · Potenciación

| Ninja | Score | Banda experimental | Magnitud normalizada | Cobertura normalizada | Disponibilidad | Puntos locales / compatibles | Condicional | Receptores elegibles | Puntos M/C/A |
|---|---:|---|---:|---:|---:|---:|---|---:|---|
| Hayate&Yugao | 63.97 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 49.04/6.92/8.00 |
| Hinata the Last | 63.97 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 49.04/6.92/8.00 |
| Hiruko Sasori | 63.97 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 49.04/6.92/8.00 |
| Human Path Pain | 63.97 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 49.04/6.92/8.00 |
| Karin (Guyver) | 63.97 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 49.04/6.92/8.00 |
| Kawaki | 63.97 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 49.04/6.92/8.00 |
| Kyūbi Minato | 63.97 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 49.04/6.92/8.00 |
| Legend Madara | 63.97 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 49.04/6.92/8.00 |
| Might Gai (Gate of Death) | 63.97 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 49.04/6.92/8.00 |
| Naruto (6-tails mode) | 63.97 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 49.04/6.92/8.00 |
| Pain Animal Path | 63.97 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 49.04/6.92/8.00 |
| Reanimated Deidara | 63.97 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 49.04/6.92/8.00 |
| Snow Sakura | 63.97 | High | 0.613 | 0.577 | 1.000 | 30 | No | 38/38 | 49.04/6.92/8.00 |
| Tsunade-Sakura (Summer) | 63.97 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 49.04/6.92/8.00 |
| Ōtsutsuki Isshiki | 63.97 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 49.04/6.92/8.00 |
| Uzumaki Naruko | 62.91 | Moderate | 0.613 | 0.489 | 1.000 | 30 | No | 21/38 | 49.04/5.87/8.00 |
| 6th Mizukage Chojuro | 61.29 | Moderate | 0.613 | 0.354 | 1.000 | 30 | Sí; no certifica mínimo incondicional | 38/38 | 49.04/4.25/8.00 |
| Otsutsuki Jigen | 52.65 | Moderate | 0.613 | 0.300 | 0.000 | 30 | Sí; no certifica mínimo incondicional | 37/39 | 49.04/3.60/0.00 |
| 5-tail Han | 46.73 | Moderate | 0.398 | 0.577 | 1.000 | 25 | No | 39/39 | 31.80/6.92/8.00 |
| Kamado Nezuko | 46.73 | Moderate | 0.398 | 0.577 | 1.000 | 25 | No | 38/38 | 31.80/6.92/8.00 |
| Natsu Dragneel | 46.73 | Moderate | 0.398 | 0.577 | 1.000 | 25 | No | 39/39 | 31.80/6.92/8.00 |
| Uzumaki Kushina (Summer) | 46.73 | Moderate | 0.398 | 0.577 | 1.000 | 25 | No | 38/38 | 31.80/6.92/8.00 |
| Warrior Sakura | 46.73 | Moderate | 0.398 | 0.577 | 1.000 | 25 | No | 39/39 | 31.80/6.92/8.00 |
| Uchiha Mikoto | 40.04 | Minor | 0.325 | 0.506 | 1.000 | 20 | No | 28/38 | 25.97/6.07/8.00 |
| Hyakki Sasori | 37.66 | Minor | 0.325 | 0.308 | 1.000 | 20 | Sí; no certifica mínimo incondicional | 37/38 | 25.97/3.69/8.00 |
| Cyber Naruto | 33.87 | Minor | 0.248 | 0.501 | 1.000 | 15 | No | 28/39 | 19.85/6.02/8.00 |
| Christmas Mito | 32.10 | Minor | 0.248 | 0.354 | 1.000 | 15 | Sí; no certifica mínimo incondicional | 38/38 | 19.85/4.25/8.00 |
| Gekko Hayate | 31.45 | Minor | 0.248 | 0.300 | 1.000 | 15 | Sí; no certifica mínimo incondicional | 37/39 | 19.85/3.60/8.00 |
| Cursed Tayuya | 31.39 | Minor | 0.248 | 0.295 | 1.000 | 15 | Sí; no certifica mínimo incondicional | 36/38 | 19.85/3.54/8.00 |
| Hinata (Soccer Star) | 21.63 | Minor | 0.126 | 0.293 | 1.000 | 5 | Sí; no certifica mínimo incondicional | 39/39 | 10.11/3.52/8.00 |

## MAX · A_priorities · Aplicación

| Ninja | Score | Banda experimental | P | R | N | C | I | D | Complemento X | Intentos principales | Tasa media nominal principal | Variante / Nature | Puntos P/R/N/C/I/D/X |
|---|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|---|
| Kamado Nezuko | 77.27 | Very High | 1.000 | 0.719 | 0.723 | 0.640 | 0.672 | 0.500 | 0.365 | 2.000 | 115.000 | SPECIAL / WATER | 30.00/20.14/10.13/7.68/6.72/1.50/1.09 |
| Shikamaru Nara | 73.70 | Very High | 1.000 | 0.606 | 0.723 | 0.640 | 0.744 | 0.500 | 0.000 | 2.000 | 100.000 | SPECIAL / NONE | 30.00/16.96/10.13/7.68/7.44/1.50/0.00 |
| Mitarashi Anko | 71.59 | Very High | 1.000 | 0.533 | 0.723 | 0.640 | 0.737 | 0.500 | 0.000 | 2.000 | 95.000 | SPECIAL / NONE | 30.00/14.92/10.13/7.68/7.37/1.50/0.00 |
| Orochimaru from Boruto | 70.71 | Very High | 1.000 | 0.408 | 0.868 | 0.640 | 0.685 | 0.500 | 0.365 | 3.000 | 90.000 | SPECIAL / NONE | 30.00/11.43/12.16/7.68/6.85/1.50/1.09 |
| Kimono Kurenai | 70.05 | Very High | 1.000 | 0.533 | 0.723 | 0.640 | 0.554 | 0.500 | 0.096 | 2.000 | 95.000 | PUBLISHED_UNSPECIFIED / NONE | 30.00/14.92/10.13/7.68/5.54/1.50/0.29 |
| Pain Animal Path | 68.30 | High | 1.000 | — | 0.373 | 0.640 | 0.272 | 0.500 | — | 1.000 | — | NORMAL / NONE | 43.48/—/7.57/11.13/3.94/2.17/— |
| Indra&Ashura | 67.58 | Very High | 1.000 | 0.408 | 0.723 | 0.640 | 0.685 | 0.500 | 0.000 | 2.000 | 90.000 | SPECIAL / NONE | 30.00/11.43/10.13/7.68/6.85/1.50/0.00 |
| Baryon Naruto | 66.93 | High | 1.000 | 0.408 | 0.723 | 0.640 | 0.620 | 0.500 | 0.000 | 2.000 | 90.000 | PUBLISHED_UNSPECIFIED / NONE | 30.00/11.43/10.13/7.68/6.20/1.50/0.00 |
| Miko Shion | 66.25 | High | 1.000 | 0.606 | 0.373 | 0.640 | 0.489 | 0.500 | 0.000 | 1.000 | 100.000 | PUBLISHED_UNSPECIFIED / NONE | 30.00/16.96/5.23/7.68/4.89/1.50/0.00 |
| Naraka Path Pain | 66.24 | High | 1.000 | 0.606 | 0.373 | 0.640 | 0.449 | 0.500 | 0.128 | 1.000 | 100.000 | PUBLISHED_UNSPECIFIED / NONE | 30.00/16.96/5.23/7.68/4.49/1.50/0.38 |
| Snow Sakura | 65.87 | High | 1.000 | 0.768 | 0.373 | 0.100 | 0.643 | 0.500 | 0.000 | 1.000 | 180.000 | PUBLISHED_UNSPECIFIED / NONE | 30.00/21.51/5.23/1.20/6.43/1.50/0.00 |
| Hotaru | 64.79 | High | 1.000 | — | 0.589 | 0.100 | 0.376 | 0.500 | — | 1.350 | — | NORMAL / NONE | 43.48/—/11.95/1.74/5.44/2.17/— |
| Sasuke (Taka) | 64.25 | High | 1.000 | — | 0.373 | 0.240 | 0.473 | 0.500 | — | 1.000 | — | SPECIAL / NONE | 43.48/—/7.57/4.17/6.85/2.17/— |
| Orochimaru (Akatsuki) | 64.20 | High | 1.000 | 0.408 | 0.373 | 0.640 | 0.727 | 0.500 | 0.365 | 1.000 | 90.000 | SPECIAL / NONE | 30.00/11.43/5.23/7.68/7.27/1.50/1.09 |
| Uzumaki Kushina (Summer) | 64.16 | High | 1.000 | 0.719 | 0.373 | 0.240 | 0.441 | 0.500 | 0.000 | 1.000 | 115.000 | SPECIAL / FIRE | 30.00/20.14/5.23/2.88/4.41/1.50/0.00 |
| Uzumaki Menma | 63.52 | High | 1.000 | 0.408 | 0.373 | 0.640 | 0.659 | 0.500 | 0.365 | 1.000 | 90.000 | SPECIAL / NONE | 30.00/11.43/5.23/7.68/6.59/1.50/1.09 |
| Utakata | 63.38 | High | 1.000 | — | 0.373 | 0.100 | 0.581 | 0.500 | — | 1.000 | — | PUBLISHED_UNSPECIFIED / NONE | 43.48/—/7.57/1.74/8.42/2.17/— |
| Xmas Temari | 63.10 | High | 1.000 | 0.408 | 0.373 | 0.640 | 0.727 | 0.500 | 0.000 | 1.000 | 90.000 | SPECIAL / NONE | 30.00/11.43/5.23/7.68/7.27/1.50/0.00 |
| Uchiha Sarada | 62.95 | Moderate | 1.000 | 0.408 | 0.373 | 0.640 | 0.711 | 0.500 | 0.000 | 1.000 | 90.000 | SPECIAL / NONE | 30.00/11.43/5.23/7.68/7.11/1.50/0.00 |
| Terumi Mei | 62.66 | Moderate | 1.000 | 0.408 | 0.373 | 0.640 | 0.574 | 0.500 | 0.365 | 1.000 | 90.000 | PUBLISHED_UNSPECIFIED / NONE | 30.00/11.43/5.23/7.68/5.74/1.50/1.09 |
| Daiguren Toshiro | 62.65 | Moderate | 1.000 | 0.533 | 0.373 | 0.640 | 0.333 | 0.500 | 0.000 | 1.000 | 95.000 | PUBLISHED_UNSPECIFIED / NONE | 30.00/14.92/5.23/7.68/3.33/1.50/0.00 |
| Summer Pain | 62.42 | Moderate | 1.000 | 0.408 | 0.373 | 0.640 | 0.659 | 0.500 | 0.000 | 1.000 | 90.000 | SPECIAL / NONE | 30.00/11.43/5.23/7.68/6.59/1.50/0.00 |
| Uchiha Hikari | 62.42 | Moderate | 1.000 | 0.408 | 0.373 | 0.640 | 0.659 | 0.500 | 0.000 | 1.000 | 90.000 | SPECIAL / NONE | 30.00/11.43/5.23/7.68/6.59/1.50/0.00 |
| Sakon Ukon | 62.37 | Moderate | 1.000 | 0.606 | 0.373 | 0.240 | 0.581 | 0.500 | 0.000 | 1.000 | 100.000 | PUBLISHED_UNSPECIFIED / NONE | 30.00/16.96/5.23/2.88/5.81/1.50/0.00 |
| Shizuka | 62.29 | Moderate | 1.000 | 0.687 | 0.373 | 0.240 | 0.333 | 0.500 | 0.036 | 1.000 | 110.000 | PUBLISHED_UNSPECIFIED / NONE | 30.00/19.25/5.23/2.88/3.33/1.50/0.11 |
| Hyakki Sasori | 62.03 | Moderate | 1.000 | 0.408 | 0.373 | 0.640 | 0.620 | 0.500 | 0.000 | 1.000 | 90.000 | NORMAL / NONE | 30.00/11.43/5.23/7.68/6.20/1.50/0.00 |
| Kurotsuchi | 61.93 | Moderate | 1.000 | 0.408 | 0.373 | 0.640 | 0.581 | 0.500 | 0.096 | 1.000 | 90.000 | PUBLISHED_UNSPECIFIED / NONE | 30.00/11.43/5.23/7.68/5.81/1.50/0.29 |
| Warrior Sakura | 61.42 | Moderate | 1.000 | — | 0.373 | 0.100 | 0.445 | 0.500 | — | 1.000 | — | SPECIAL / NONE | 43.48/—/7.57/1.74/6.45/2.17/— |
| Warlord Sakura | 60.97 | Moderate | 1.000 | 0.606 | 0.373 | 0.240 | 0.412 | 0.500 | 0.096 | 1.000 | 100.000 | PUBLISHED_UNSPECIFIED / NONE | 30.00/16.96/5.23/2.88/4.12/1.50/0.29 |
| 6th Mizukage Chojuro | 60.68 | Moderate | 1.000 | 0.408 | 0.373 | 0.640 | 0.376 | 0.500 | 0.365 | 1.000 | 90.000 | PUBLISHED_UNSPECIFIED / NONE | 30.00/11.43/5.23/7.68/3.76/1.50/1.09 |
| Uzumaki Boruto | 60.27 | Moderate | 1.000 | — | 0.373 | 0.100 | 0.366 | 0.500 | — | 1.000 | — | SPECIAL / NONE | 43.48/—/7.57/1.74/5.30/2.17/— |
| Uchiha Mikoto | 59.88 | Moderate | 1.000 | 0.408 | 0.373 | 0.640 | 0.376 | 0.500 | 0.096 | 1.000 | 90.000 | PUBLISHED_UNSPECIFIED / NONE | 30.00/11.43/5.23/7.68/3.76/1.50/0.29 |
| Hades | 59.74 | Minor | 1.000 | — | 0.373 | 0.100 | 0.329 | 0.500 | — | 1.000 | — | NORMAL / NONE | 43.48/—/7.57/1.74/4.77/2.17/— |
| Kashin Koji | 59.73 | Minor | 1.000 | — | 0.373 | 0.100 | 0.329 | 0.500 | — | 1.000 | — | SPECIAL / NONE | 43.48/—/7.57/1.74/4.76/2.17/— |
| Hashirama-Madara | 58.84 | Minor | 1.000 | 0.295 | 0.723 | 0.370 | 0.452 | 0.500 | 0.000 | 2.000 | 85.000 | SPECIAL / NONE | 30.00/8.25/10.13/4.44/4.52/1.50/0.00 |
| 1-Tail Gaara | 58.72 | Minor | 1.000 | 0.408 | 0.373 | 0.640 | 0.289 | 0.500 | 0.000 | 1.000 | 90.000 | PUBLISHED_UNSPECIFIED / NONE | 30.00/11.43/5.23/7.68/2.89/1.50/0.00 |
| Hyūga Neji | 57.75 | Minor | 1.000 | 0.408 | 0.373 | 0.240 | 0.643 | 0.500 | 0.096 | 1.000 | 90.000 | SPECIAL / NONE | 30.00/11.43/5.23/2.88/6.43/1.50/0.29 |
| Mitsuki | 57.61 | Minor | 1.000 | 0.279 | 0.373 | 0.640 | 0.512 | 0.500 | 0.096 | 1.000 | 80.000 | PUBLISHED_UNSPECIFIED / NONE | 30.00/7.80/5.23/7.68/5.12/1.50/0.29 |
| Sage Dragon Kabuto | 57.22 | Minor | 1.000 | 0.279 | 0.373 | 0.640 | 0.472 | 0.500 | 0.096 | 1.000 | 80.000 | PUBLISHED_UNSPECIFIED / NONE | 30.00/7.80/5.23/7.68/4.72/1.50/0.29 |
| Urashiki Ōtsutsuki | 56.60 | Minor | 1.000 | 0.533 | 0.373 | 0.100 | 0.376 | 0.500 | 0.000 | 1.000 | 95.000 | NORMAL / NONE | 30.00/14.92/5.23/1.20/3.76/1.50/0.00 |
| Cursed Tayuya | 56.37 | Minor | 1.000 | 0.279 | 0.373 | 0.640 | 0.416 | 0.500 | 0.000 | 1.000 | 80.000 | PUBLISHED_UNSPECIFIED / NONE | 30.00/7.80/5.23/7.68/4.16/1.50/0.00 |
| Reanimated Hidan | 40.42 | Minor | 0.000 | 0.533 | 0.723 | 0.640 | 0.620 | 0.500 | 0.000 | 2.000 | 95.000 | PUBLISHED_UNSPECIFIED / NONE | 0.00/14.92/10.13/7.68/6.20/1.50/0.00 |
| Christmas Mito | 36.15 | Minor | 0.000 | 0.687 | 0.373 | 0.240 | 0.620 | 0.500 | 0.365 | 1.000 | 110.000 | NORMAL / NONE | 0.00/19.25/5.23/2.88/6.20/1.50/1.09 |
| Uzumaki Naruko | 34.20 | Minor | 0.000 | 0.687 | 0.373 | 0.240 | 0.535 | 0.500 | 0.000 | 1.000 | 110.000 | PUBLISHED_UNSPECIFIED / NONE | 0.00/19.25/5.23/2.88/5.35/1.50/0.00 |
| Yugao Uzuki | 31.18 | Minor | 0.000 | 0.408 | 0.373 | 0.640 | 0.535 | 0.500 | 0.000 | 1.000 | 90.000 | PUBLISHED_UNSPECIFIED / NONE | 0.00/11.43/5.23/7.68/5.35/1.50/0.00 |
| Armored Jiraiya | 29.59 | Minor | 0.000 | 0.408 | 0.373 | 0.640 | 0.376 | 0.500 | 0.000 | 1.000 | 90.000 | PUBLISHED_UNSPECIFIED / NONE | 0.00/11.43/5.23/7.68/3.76/1.50/0.00 |
| 4-Tail Roshi | 29.59 | Minor | 0.000 | 0.606 | 0.373 | 0.240 | 0.302 | 0.500 | 0.000 | 1.000 | 100.000 | NORMAL / NONE | 0.00/16.96/5.23/2.88/3.02/1.50/0.00 |

### MAX · A_priorities · Potenciación

| Ninja | Score | Banda experimental | Magnitud normalizada | Cobertura normalizada | Disponibilidad | Puntos locales / compatibles | Condicional | Receptores elegibles | Puntos M/C/A |
|---|---:|---|---:|---:|---:|---:|---|---:|---|
| Hayate&Yugao | 63.37 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 45.98/10.39/7.00 |
| Hinata the Last | 63.37 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 45.98/10.39/7.00 |
| Hiruko Sasori | 63.37 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 45.98/10.39/7.00 |
| Human Path Pain | 63.37 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 45.98/10.39/7.00 |
| Karin (Guyver) | 63.37 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 45.98/10.39/7.00 |
| Kawaki | 63.37 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 45.98/10.39/7.00 |
| Kusanagi Kyo | 63.37 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 45.98/10.39/7.00 |
| Kyūbi Minato | 63.37 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 45.98/10.39/7.00 |
| Legend Madara | 63.37 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 45.98/10.39/7.00 |
| Might Gai (Gate of Death) | 63.37 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 45.98/10.39/7.00 |
| Naruto (6-tails mode) | 63.37 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 45.98/10.39/7.00 |
| Pain Animal Path | 63.37 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 45.98/10.39/7.00 |
| Reanimated Deidara | 63.37 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 45.98/10.39/7.00 |
| Snow Sakura | 63.37 | High | 0.613 | 0.577 | 1.000 | 30 | No | 38/38 | 45.98/10.39/7.00 |
| Tsunade-Sakura (Summer) | 63.37 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 45.98/10.39/7.00 |
| Ōtsutsuki Isshiki | 63.37 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 45.98/10.39/7.00 |
| Uzumaki Naruko | 61.78 | Moderate | 0.613 | 0.489 | 1.000 | 30 | No | 21/38 | 45.98/8.80/7.00 |
| 6th Mizukage Chojuro | 59.35 | Moderate | 0.613 | 0.354 | 1.000 | 30 | Sí; no certifica mínimo incondicional | 38/38 | 45.98/6.37/7.00 |
| Armored Jiraiya | 58.52 | Moderate | 0.613 | 0.308 | 1.000 | 30 | Sí; no certifica mínimo incondicional | 37/38 | 45.98/5.54/7.00 |
| Otsutsuki Jigen | 51.38 | Moderate | 0.613 | 0.300 | 0.000 | 30 | Sí; no certifica mínimo incondicional | 37/39 | 45.98/5.40/0.00 |
| 5-tail Han | 47.20 | Moderate | 0.398 | 0.577 | 1.000 | 25 | No | 39/39 | 29.82/10.39/7.00 |
| Kamado Nezuko | 47.20 | Moderate | 0.398 | 0.577 | 1.000 | 25 | No | 38/38 | 29.82/10.39/7.00 |
| Natsu Dragneel | 47.20 | Moderate | 0.398 | 0.577 | 1.000 | 25 | No | 39/39 | 29.82/10.39/7.00 |
| Uzumaki Kushina (Summer) | 47.20 | Moderate | 0.398 | 0.577 | 1.000 | 25 | No | 38/38 | 29.82/10.39/7.00 |
| Warrior Sakura | 47.20 | Moderate | 0.398 | 0.577 | 1.000 | 25 | No | 39/39 | 29.82/10.39/7.00 |
| Uchiha Mikoto | 40.45 | Minor | 0.325 | 0.506 | 1.000 | 20 | No | 28/38 | 24.35/9.10/7.00 |
| Hyakki Sasori | 36.89 | Minor | 0.325 | 0.308 | 1.000 | 20 | Sí; no certifica mínimo incondicional | 37/38 | 24.35/5.54/7.00 |
| Cyber Naruto | 34.63 | Minor | 0.248 | 0.501 | 1.000 | 15 | No | 28/39 | 18.61/9.03/7.00 |
| Christmas Mito | 31.98 | Minor | 0.248 | 0.354 | 1.000 | 15 | Sí; no certifica mínimo incondicional | 38/38 | 18.61/6.37/7.00 |
| Susano Itachi&Sasuke | 31.23 | Minor | 0.248 | 0.313 | 1.000 | 15 | Sí; no certifica mínimo incondicional | 38/39 | 18.61/5.63/7.00 |
| Gekko Hayate | 31.01 | Minor | 0.248 | 0.300 | 1.000 | 15 | Sí; no certifica mínimo incondicional | 37/39 | 18.61/5.40/7.00 |
| Cursed Tayuya | 30.92 | Minor | 0.248 | 0.295 | 1.000 | 15 | Sí; no certifica mínimo incondicional | 36/38 | 18.61/5.31/7.00 |
| Shizuka | 28.71 | Minor | 0.175 | 0.479 | 1.000 | 10 | No | 17/38 | 13.10/8.61/7.00 |
| Hinata (Soccer Star) | 21.76 | Minor | 0.126 | 0.293 | 1.000 | 5 | Sí; no certifica mínimo incondicional | 39/39 | 9.48/5.28/7.00 |

## MAX · B_breadth · Aplicación

| Ninja | Score | Banda experimental | P | R | N | C | I | D | Complemento X | Intentos principales | Tasa media nominal principal | Variante / Nature | Puntos P/R/N/C/I/D/X |
|---|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|---|
| Kamado Nezuko | 76.70 | Very High | 1.000 | 0.719 | 0.723 | 0.640 | 0.672 | 0.500 | 0.365 | 2.000 | 115.000 | SPECIAL / WATER | 28.00/17.27/13.02/9.60/6.72/1.00/1.09 |
| Shikamaru Nara | 73.59 | Very High | 1.000 | 0.606 | 0.723 | 0.640 | 0.744 | 0.500 | 0.000 | 2.000 | 100.000 | SPECIAL / NONE | 28.00/14.53/13.02/9.60/7.44/1.00/0.00 |
| Orochimaru from Boruto | 71.97 | Very High | 1.000 | 0.408 | 0.868 | 0.640 | 0.685 | 0.500 | 0.365 | 3.000 | 90.000 | SPECIAL / NONE | 28.00/9.79/15.63/9.60/6.85/1.00/1.09 |
| Mitarashi Anko | 71.78 | Very High | 1.000 | 0.533 | 0.723 | 0.640 | 0.737 | 0.500 | 0.000 | 2.000 | 95.000 | SPECIAL / NONE | 28.00/12.79/13.02/9.60/7.37/1.00/0.00 |
| Kimono Kurenai | 70.24 | Very High | 1.000 | 0.533 | 0.723 | 0.640 | 0.554 | 0.500 | 0.096 | 2.000 | 95.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/12.79/13.02/9.60/5.54/1.00/0.29 |
| Indra&Ashura | 68.27 | Very High | 1.000 | 0.408 | 0.723 | 0.640 | 0.685 | 0.500 | 0.000 | 2.000 | 90.000 | SPECIAL / NONE | 28.00/9.79/13.02/9.60/6.85/1.00/0.00 |
| Baryon Naruto | 67.61 | Very High | 1.000 | 0.408 | 0.723 | 0.640 | 0.620 | 0.500 | 0.000 | 2.000 | 90.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/9.79/13.02/9.60/6.20/1.00/0.00 |
| Pain Animal Path | 65.80 | High | 1.000 | — | 0.373 | 0.640 | 0.272 | 0.500 | — | 1.000 | — | NORMAL / NONE | 38.36/—/9.21/13.15/3.72/1.37/— |
| Miko Shion | 64.74 | High | 1.000 | 0.606 | 0.373 | 0.640 | 0.489 | 0.500 | 0.000 | 1.000 | 100.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/14.53/6.72/9.60/4.89/1.00/0.00 |
| Naraka Path Pain | 64.73 | High | 1.000 | 0.606 | 0.373 | 0.640 | 0.449 | 0.500 | 0.128 | 1.000 | 100.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/14.53/6.72/9.60/4.49/1.00/0.38 |
| Orochimaru (Akatsuki) | 63.48 | High | 1.000 | 0.408 | 0.373 | 0.640 | 0.727 | 0.500 | 0.365 | 1.000 | 90.000 | SPECIAL / NONE | 28.00/9.79/6.72/9.60/7.27/1.00/1.09 |
| Uzumaki Menma | 62.80 | High | 1.000 | 0.408 | 0.373 | 0.640 | 0.659 | 0.500 | 0.365 | 1.000 | 90.000 | SPECIAL / NONE | 28.00/9.79/6.72/9.60/6.59/1.00/1.09 |
| Xmas Temari | 62.39 | High | 1.000 | 0.408 | 0.373 | 0.640 | 0.727 | 0.500 | 0.000 | 1.000 | 90.000 | SPECIAL / NONE | 28.00/9.79/6.72/9.60/7.27/1.00/0.00 |
| Uchiha Sarada | 62.23 | High | 1.000 | 0.408 | 0.373 | 0.640 | 0.711 | 0.500 | 0.000 | 1.000 | 90.000 | SPECIAL / NONE | 28.00/9.79/6.72/9.60/7.11/1.00/0.00 |
| Snow Sakura | 62.09 | High | 1.000 | 0.768 | 0.373 | 0.100 | 0.643 | 0.500 | 0.000 | 1.000 | 180.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/18.44/6.72/1.50/6.43/1.00/0.00 |
| Terumi Mei | 61.94 | High | 1.000 | 0.408 | 0.373 | 0.640 | 0.574 | 0.500 | 0.365 | 1.000 | 90.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/9.79/6.72/9.60/5.74/1.00/1.09 |
| Summer Pain | 61.70 | High | 1.000 | 0.408 | 0.373 | 0.640 | 0.659 | 0.500 | 0.000 | 1.000 | 90.000 | SPECIAL / NONE | 28.00/9.79/6.72/9.60/6.59/1.00/0.00 |
| Uchiha Hikari | 61.70 | High | 1.000 | 0.408 | 0.373 | 0.640 | 0.659 | 0.500 | 0.000 | 1.000 | 90.000 | SPECIAL / NONE | 28.00/9.79/6.72/9.60/6.59/1.00/0.00 |
| Hotaru | 61.45 | Moderate | 1.000 | — | 0.589 | 0.100 | 0.376 | 0.500 | — | 1.350 | — | NORMAL / NONE | 38.36/—/14.52/2.05/5.15/1.37/— |
| Daiguren Toshiro | 61.44 | Moderate | 1.000 | 0.533 | 0.373 | 0.640 | 0.333 | 0.500 | 0.000 | 1.000 | 95.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/12.79/6.72/9.60/3.33/1.00/0.00 |
| Hyakki Sasori | 61.31 | Moderate | 1.000 | 0.408 | 0.373 | 0.640 | 0.620 | 0.500 | 0.000 | 1.000 | 90.000 | NORMAL / NONE | 28.00/9.79/6.72/9.60/6.20/1.00/0.00 |
| Kurotsuchi | 61.21 | Moderate | 1.000 | 0.408 | 0.373 | 0.640 | 0.581 | 0.500 | 0.096 | 1.000 | 90.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/9.79/6.72/9.60/5.81/1.00/0.29 |
| Uzumaki Kushina (Summer) | 60.99 | Moderate | 1.000 | 0.719 | 0.373 | 0.240 | 0.441 | 0.500 | 0.000 | 1.000 | 115.000 | SPECIAL / FIRE | 28.00/17.27/6.72/3.60/4.41/1.00/0.00 |
| Sasuke (Taka) | 60.34 | Moderate | 1.000 | — | 0.373 | 0.240 | 0.473 | 0.500 | — | 1.000 | — | SPECIAL / NONE | 38.36/—/9.21/4.93/6.48/1.37/— |
| 6th Mizukage Chojuro | 59.96 | Moderate | 1.000 | 0.408 | 0.373 | 0.640 | 0.376 | 0.500 | 0.365 | 1.000 | 90.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/9.79/6.72/9.60/3.76/1.00/1.09 |
| Sakon Ukon | 59.66 | Moderate | 1.000 | 0.606 | 0.373 | 0.240 | 0.581 | 0.500 | 0.000 | 1.000 | 100.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/14.53/6.72/3.60/5.81/1.00/0.00 |
| Shizuka | 59.25 | Moderate | 1.000 | 0.687 | 0.373 | 0.240 | 0.333 | 0.500 | 0.036 | 1.000 | 110.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/16.50/6.72/3.60/3.33/1.00/0.11 |
| Hashirama-Madara | 59.16 | Moderate | 1.000 | 0.295 | 0.723 | 0.370 | 0.452 | 0.500 | 0.000 | 2.000 | 85.000 | SPECIAL / NONE | 28.00/7.07/13.02/5.55/4.52/1.00/0.00 |
| Uchiha Mikoto | 59.16 | Moderate | 1.000 | 0.408 | 0.373 | 0.640 | 0.376 | 0.500 | 0.096 | 1.000 | 90.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/9.79/6.72/9.60/3.76/1.00/0.29 |
| Utakata | 58.94 | Moderate | 1.000 | — | 0.373 | 0.100 | 0.581 | 0.500 | — | 1.000 | — | PUBLISHED_UNSPECIFIED / NONE | 38.36/—/9.21/2.05/7.96/1.37/— |
| Warlord Sakura | 58.26 | Moderate | 1.000 | 0.606 | 0.373 | 0.240 | 0.412 | 0.500 | 0.096 | 1.000 | 100.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/14.53/6.72/3.60/4.12/1.00/0.29 |
| 1-Tail Gaara | 58.00 | Moderate | 1.000 | 0.408 | 0.373 | 0.640 | 0.289 | 0.500 | 0.000 | 1.000 | 90.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/9.79/6.72/9.60/2.89/1.00/0.00 |
| Mitsuki | 57.41 | Minor | 1.000 | 0.279 | 0.373 | 0.640 | 0.512 | 0.500 | 0.096 | 1.000 | 80.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/6.68/6.72/9.60/5.12/1.00/0.29 |
| Warrior Sakura | 57.08 | Minor | 1.000 | — | 0.373 | 0.100 | 0.445 | 0.500 | — | 1.000 | — | SPECIAL / NONE | 38.36/—/9.21/2.05/6.10/1.37/— |
| Sage Dragon Kabuto | 57.02 | Minor | 1.000 | 0.279 | 0.373 | 0.640 | 0.472 | 0.500 | 0.096 | 1.000 | 80.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/6.68/6.72/9.60/4.72/1.00/0.29 |
| Cursed Tayuya | 56.17 | Minor | 1.000 | 0.279 | 0.373 | 0.640 | 0.416 | 0.500 | 0.000 | 1.000 | 80.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/6.68/6.72/9.60/4.16/1.00/0.00 |
| Uzumaki Boruto | 56.00 | Minor | 1.000 | — | 0.373 | 0.100 | 0.366 | 0.500 | — | 1.000 | — | SPECIAL / NONE | 38.36/—/9.21/2.05/5.01/1.37/— |
| Hyūga Neji | 55.83 | Minor | 1.000 | 0.408 | 0.373 | 0.240 | 0.643 | 0.500 | 0.096 | 1.000 | 90.000 | SPECIAL / NONE | 28.00/9.79/6.72/3.60/6.43/1.00/0.29 |
| Hades | 55.50 | Minor | 1.000 | — | 0.373 | 0.100 | 0.329 | 0.500 | — | 1.000 | — | NORMAL / NONE | 38.36/—/9.21/2.05/4.51/1.37/— |
| Kashin Koji | 55.49 | Minor | 1.000 | — | 0.373 | 0.100 | 0.329 | 0.500 | — | 1.000 | — | SPECIAL / NONE | 38.36/—/9.21/2.05/4.50/1.37/— |
| Urashiki Ōtsutsuki | 53.76 | Minor | 1.000 | 0.533 | 0.373 | 0.100 | 0.376 | 0.500 | 0.000 | 1.000 | 95.000 | NORMAL / NONE | 28.00/12.79/6.72/1.50/3.76/1.00/0.00 |
| Reanimated Hidan | 42.61 | Minor | 0.000 | 0.533 | 0.723 | 0.640 | 0.620 | 0.500 | 0.000 | 2.000 | 95.000 | PUBLISHED_UNSPECIFIED / NONE | 0.00/12.79/13.02/9.60/6.20/1.00/0.00 |
| Christmas Mito | 35.11 | Minor | 0.000 | 0.687 | 0.373 | 0.240 | 0.620 | 0.500 | 0.365 | 1.000 | 110.000 | NORMAL / NONE | 0.00/16.50/6.72/3.60/6.20/1.00/1.09 |
| Uzumaki Naruko | 33.16 | Minor | 0.000 | 0.687 | 0.373 | 0.240 | 0.535 | 0.500 | 0.000 | 1.000 | 110.000 | PUBLISHED_UNSPECIFIED / NONE | 0.00/16.50/6.72/3.60/5.35/1.00/0.00 |
| Yugao Uzuki | 32.46 | Minor | 0.000 | 0.408 | 0.373 | 0.640 | 0.535 | 0.500 | 0.000 | 1.000 | 90.000 | PUBLISHED_UNSPECIFIED / NONE | 0.00/9.79/6.72/9.60/5.35/1.00/0.00 |
| Armored Jiraiya | 30.87 | Minor | 0.000 | 0.408 | 0.373 | 0.640 | 0.376 | 0.500 | 0.000 | 1.000 | 90.000 | PUBLISHED_UNSPECIFIED / NONE | 0.00/9.79/6.72/9.60/3.76/1.00/0.00 |
| 4-Tail Roshi | 28.88 | Minor | 0.000 | 0.606 | 0.373 | 0.240 | 0.302 | 0.500 | 0.000 | 1.000 | 100.000 | NORMAL / NONE | 0.00/14.53/6.72/3.60/3.02/1.00/0.00 |

### MAX · B_breadth · Potenciación

| Ninja | Score | Banda experimental | Magnitud normalizada | Cobertura normalizada | Disponibilidad | Puntos locales / compatibles | Condicional | Receptores elegibles | Puntos M/C/A |
|---|---:|---|---:|---:|---:|---:|---|---:|---|
| Hayate&Yugao | 64.27 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 39.85/14.43/10.00 |
| Hinata the Last | 64.27 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 39.85/14.43/10.00 |
| Hiruko Sasori | 64.27 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 39.85/14.43/10.00 |
| Human Path Pain | 64.27 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 39.85/14.43/10.00 |
| Karin (Guyver) | 64.27 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 39.85/14.43/10.00 |
| Kawaki | 64.27 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 39.85/14.43/10.00 |
| Kusanagi Kyo | 64.27 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 39.85/14.43/10.00 |
| Kyūbi Minato | 64.27 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 39.85/14.43/10.00 |
| Legend Madara | 64.27 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 39.85/14.43/10.00 |
| Might Gai (Gate of Death) | 64.27 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 39.85/14.43/10.00 |
| Naruto (6-tails mode) | 64.27 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 39.85/14.43/10.00 |
| Pain Animal Path | 64.27 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 39.85/14.43/10.00 |
| Reanimated Deidara | 64.27 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 39.85/14.43/10.00 |
| Snow Sakura | 64.27 | High | 0.613 | 0.577 | 1.000 | 30 | No | 38/38 | 39.85/14.43/10.00 |
| Tsunade-Sakura (Summer) | 64.27 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 39.85/14.43/10.00 |
| Ōtsutsuki Isshiki | 64.27 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 39.85/14.43/10.00 |
| Uzumaki Naruko | 62.07 | Moderate | 0.613 | 0.489 | 1.000 | 30 | No | 21/38 | 39.85/12.22/10.00 |
| 6th Mizukage Chojuro | 58.70 | Moderate | 0.613 | 0.354 | 1.000 | 30 | Sí; no certifica mínimo incondicional | 38/38 | 39.85/8.85/10.00 |
| Armored Jiraiya | 57.54 | Moderate | 0.613 | 0.308 | 1.000 | 30 | Sí; no certifica mínimo incondicional | 37/38 | 39.85/7.69/10.00 |
| 5-tail Han | 50.27 | Moderate | 0.398 | 0.577 | 1.000 | 25 | No | 39/39 | 25.84/14.43/10.00 |
| Kamado Nezuko | 50.27 | Moderate | 0.398 | 0.577 | 1.000 | 25 | No | 38/38 | 25.84/14.43/10.00 |
| Natsu Dragneel | 50.27 | Moderate | 0.398 | 0.577 | 1.000 | 25 | No | 39/39 | 25.84/14.43/10.00 |
| Uzumaki Kushina (Summer) | 50.27 | Moderate | 0.398 | 0.577 | 1.000 | 25 | No | 38/38 | 25.84/14.43/10.00 |
| Warrior Sakura | 50.27 | Moderate | 0.398 | 0.577 | 1.000 | 25 | No | 39/39 | 25.84/14.43/10.00 |
| Otsutsuki Jigen | 47.35 | Minor | 0.613 | 0.300 | 0.000 | 30 | Sí; no certifica mínimo incondicional | 37/39 | 39.85/7.50/0.00 |
| Uchiha Mikoto | 43.74 | Minor | 0.325 | 0.506 | 1.000 | 20 | No | 28/38 | 21.10/12.64/10.00 |
| Hyakki Sasori | 38.79 | Minor | 0.325 | 0.308 | 1.000 | 20 | Sí; no certifica mínimo incondicional | 37/38 | 21.10/7.69/10.00 |
| Cyber Naruto | 38.66 | Minor | 0.248 | 0.501 | 1.000 | 15 | No | 28/39 | 16.13/12.53/10.00 |
| Christmas Mito | 34.98 | Minor | 0.248 | 0.354 | 1.000 | 15 | Sí; no certifica mínimo incondicional | 38/38 | 16.13/8.85/10.00 |
| Susano Itachi&Sasuke | 33.94 | Minor | 0.248 | 0.313 | 1.000 | 15 | Sí; no certifica mínimo incondicional | 38/39 | 16.13/7.81/10.00 |
| Gekko Hayate | 33.63 | Minor | 0.248 | 0.300 | 1.000 | 15 | Sí; no certifica mínimo incondicional | 37/39 | 16.13/7.50/10.00 |
| Cursed Tayuya | 33.51 | Minor | 0.248 | 0.295 | 1.000 | 15 | Sí; no certifica mínimo incondicional | 36/38 | 16.13/7.38/10.00 |
| Shizuka | 33.32 | Minor | 0.175 | 0.479 | 1.000 | 10 | No | 17/38 | 11.35/11.96/10.00 |
| Hinata (Soccer Star) | 25.55 | Minor | 0.126 | 0.293 | 1.000 | 5 | Sí; no certifica mínimo incondicional | 39/39 | 8.21/7.33/10.00 |

## MAX · C_opening · Aplicación

| Ninja | Score | Banda experimental | P | R | N | C | I | D | Complemento X | Intentos principales | Tasa media nominal principal | Variante / Nature | Puntos P/R/N/C/I/D/X |
|---|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|---|
| Kamado Nezuko | 76.47 | Very High | 1.000 | 0.719 | 0.723 | 0.640 | 0.672 | 0.500 | 0.365 | 2.000 | 115.000 | SPECIAL / WATER | 28.00/18.71/9.40/7.68/10.08/1.50/1.09 |
| Shikamaru Nara | 73.49 | Very High | 1.000 | 0.606 | 0.723 | 0.640 | 0.744 | 0.500 | 0.000 | 2.000 | 100.000 | SPECIAL / NONE | 28.00/15.75/9.40/7.68/11.16/1.50/0.00 |
| Mitarashi Anko | 71.49 | Very High | 1.000 | 0.533 | 0.723 | 0.640 | 0.737 | 0.500 | 0.000 | 2.000 | 95.000 | SPECIAL / NONE | 28.00/13.85/9.40/7.68/11.06/1.50/0.00 |
| Orochimaru from Boruto | 70.45 | Very High | 1.000 | 0.408 | 0.868 | 0.640 | 0.685 | 0.500 | 0.365 | 3.000 | 90.000 | SPECIAL / NONE | 28.00/10.61/11.29/7.68/10.28/1.50/1.09 |
| Kimono Kurenai | 69.03 | Very High | 1.000 | 0.533 | 0.723 | 0.640 | 0.554 | 0.500 | 0.096 | 2.000 | 95.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/13.85/9.40/7.68/8.31/1.50/0.29 |
| Indra&Ashura | 67.47 | Very High | 1.000 | 0.408 | 0.723 | 0.640 | 0.685 | 0.500 | 0.000 | 2.000 | 90.000 | SPECIAL / NONE | 28.00/10.61/9.40/7.68/10.28/1.50/0.00 |
| Baryon Naruto | 66.49 | Very High | 1.000 | 0.408 | 0.723 | 0.640 | 0.620 | 0.500 | 0.000 | 2.000 | 90.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/10.61/9.40/7.68/9.30/1.50/0.00 |
| Snow Sakura | 65.17 | High | 1.000 | 0.768 | 0.373 | 0.100 | 0.643 | 0.500 | 0.000 | 1.000 | 180.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/19.98/4.85/1.20/9.64/1.50/0.00 |
| Miko Shion | 65.11 | High | 1.000 | 0.606 | 0.373 | 0.640 | 0.489 | 0.500 | 0.000 | 1.000 | 100.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/15.75/4.85/7.68/7.33/1.50/0.00 |
| Pain Animal Path | 64.94 | High | 1.000 | — | 0.373 | 0.640 | 0.272 | 0.500 | — | 1.000 | — | NORMAL / NONE | 39.44/—/6.84/10.82/5.74/2.11/— |
| Naraka Path Pain | 64.90 | High | 1.000 | 0.606 | 0.373 | 0.640 | 0.449 | 0.500 | 0.128 | 1.000 | 100.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/15.75/4.85/7.68/6.74/1.50/0.38 |
| Orochimaru (Akatsuki) | 64.65 | High | 1.000 | 0.408 | 0.373 | 0.640 | 0.727 | 0.500 | 0.365 | 1.000 | 90.000 | SPECIAL / NONE | 28.00/10.61/4.85/7.68/10.91/1.50/1.09 |
| Uzumaki Menma | 63.62 | High | 1.000 | 0.408 | 0.373 | 0.640 | 0.659 | 0.500 | 0.365 | 1.000 | 90.000 | SPECIAL / NONE | 28.00/10.61/4.85/7.68/9.88/1.50/1.09 |
| Xmas Temari | 63.55 | High | 1.000 | 0.408 | 0.373 | 0.640 | 0.727 | 0.500 | 0.000 | 1.000 | 90.000 | SPECIAL / NONE | 28.00/10.61/4.85/7.68/10.91/1.50/0.00 |
| Uchiha Sarada | 63.31 | High | 1.000 | 0.408 | 0.373 | 0.640 | 0.711 | 0.500 | 0.000 | 1.000 | 90.000 | SPECIAL / NONE | 28.00/10.61/4.85/7.68/10.67/1.50/0.00 |
| Uzumaki Kushina (Summer) | 62.55 | High | 1.000 | 0.719 | 0.373 | 0.240 | 0.441 | 0.500 | 0.000 | 1.000 | 115.000 | SPECIAL / FIRE | 28.00/18.71/4.85/2.88/6.61/1.50/0.00 |
| Summer Pain | 62.53 | High | 1.000 | 0.408 | 0.373 | 0.640 | 0.659 | 0.500 | 0.000 | 1.000 | 90.000 | SPECIAL / NONE | 28.00/10.61/4.85/7.68/9.88/1.50/0.00 |
| Uchiha Hikari | 62.53 | High | 1.000 | 0.408 | 0.373 | 0.640 | 0.659 | 0.500 | 0.000 | 1.000 | 90.000 | SPECIAL / NONE | 28.00/10.61/4.85/7.68/9.88/1.50/0.00 |
| Sasuke (Taka) | 62.43 | Moderate | 1.000 | — | 0.373 | 0.240 | 0.473 | 0.500 | — | 1.000 | — | SPECIAL / NONE | 39.44/—/6.84/4.06/9.99/2.11/— |
| Utakata | 62.35 | Moderate | 1.000 | — | 0.373 | 0.100 | 0.581 | 0.500 | — | 1.000 | — | PUBLISHED_UNSPECIFIED / NONE | 39.44/—/6.84/1.69/12.27/2.11/— |
| Terumi Mei | 62.34 | Moderate | 1.000 | 0.408 | 0.373 | 0.640 | 0.574 | 0.500 | 0.365 | 1.000 | 90.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/10.61/4.85/7.68/8.60/1.50/1.09 |
| Hotaru | 61.96 | Moderate | 1.000 | — | 0.589 | 0.100 | 0.376 | 0.500 | — | 1.350 | — | NORMAL / NONE | 39.44/—/10.78/1.69/7.94/2.11/— |
| Hyakki Sasori | 61.94 | Moderate | 1.000 | 0.408 | 0.373 | 0.640 | 0.620 | 0.500 | 0.000 | 1.000 | 90.000 | NORMAL / NONE | 28.00/10.61/4.85/7.68/9.30/1.50/0.00 |
| Sakon Ukon | 61.69 | Moderate | 1.000 | 0.606 | 0.373 | 0.240 | 0.581 | 0.500 | 0.000 | 1.000 | 100.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/15.75/4.85/2.88/8.71/1.50/0.00 |
| Kurotsuchi | 61.64 | Moderate | 1.000 | 0.408 | 0.373 | 0.640 | 0.581 | 0.500 | 0.096 | 1.000 | 90.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/10.61/4.85/7.68/8.71/1.50/0.29 |
| Daiguren Toshiro | 60.88 | Moderate | 1.000 | 0.533 | 0.373 | 0.640 | 0.333 | 0.500 | 0.000 | 1.000 | 95.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/13.85/4.85/7.68/4.99/1.50/0.00 |
| Shizuka | 60.21 | Moderate | 1.000 | 0.687 | 0.373 | 0.240 | 0.333 | 0.500 | 0.036 | 1.000 | 110.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/17.87/4.85/2.88/4.99/1.50/0.11 |
| Warrior Sakura | 59.48 | Moderate | 1.000 | — | 0.373 | 0.100 | 0.445 | 0.500 | — | 1.000 | — | SPECIAL / NONE | 39.44/—/6.84/1.69/9.40/2.11/— |
| Warlord Sakura | 59.44 | Moderate | 1.000 | 0.606 | 0.373 | 0.240 | 0.412 | 0.500 | 0.096 | 1.000 | 100.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/15.75/4.85/2.88/6.18/1.50/0.29 |
| 6th Mizukage Chojuro | 59.37 | Moderate | 1.000 | 0.408 | 0.373 | 0.640 | 0.376 | 0.500 | 0.365 | 1.000 | 90.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/10.61/4.85/7.68/5.63/1.50/1.09 |
| Uchiha Mikoto | 58.57 | Moderate | 1.000 | 0.408 | 0.373 | 0.640 | 0.376 | 0.500 | 0.096 | 1.000 | 90.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/10.61/4.85/7.68/5.63/1.50/0.29 |
| Uzumaki Boruto | 57.80 | Moderate | 1.000 | — | 0.373 | 0.100 | 0.366 | 0.500 | — | 1.000 | — | SPECIAL / NONE | 39.44/—/6.84/1.69/7.73/2.11/— |
| Hashirama-Madara | 57.78 | Minor | 1.000 | 0.295 | 0.723 | 0.370 | 0.452 | 0.500 | 0.000 | 2.000 | 85.000 | SPECIAL / NONE | 28.00/7.66/9.40/4.44/6.78/1.50/0.00 |
| Hyūga Neji | 57.77 | Minor | 1.000 | 0.408 | 0.373 | 0.240 | 0.643 | 0.500 | 0.096 | 1.000 | 90.000 | SPECIAL / NONE | 28.00/10.61/4.85/2.88/9.64/1.50/0.29 |
| Mitsuki | 57.24 | Minor | 1.000 | 0.279 | 0.373 | 0.640 | 0.512 | 0.500 | 0.096 | 1.000 | 80.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/7.24/4.85/7.68/7.68/1.50/0.29 |
| Hades | 57.03 | Minor | 1.000 | — | 0.373 | 0.100 | 0.329 | 0.500 | — | 1.000 | — | NORMAL / NONE | 39.44/—/6.84/1.69/6.96/2.11/— |
| Kashin Koji | 57.02 | Minor | 1.000 | — | 0.373 | 0.100 | 0.329 | 0.500 | — | 1.000 | — | SPECIAL / NONE | 39.44/—/6.84/1.69/6.94/2.11/— |
| 1-Tail Gaara | 56.98 | Minor | 1.000 | 0.408 | 0.373 | 0.640 | 0.289 | 0.500 | 0.000 | 1.000 | 90.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/10.61/4.85/7.68/4.34/1.50/0.00 |
| Sage Dragon Kabuto | 56.65 | Minor | 1.000 | 0.279 | 0.373 | 0.640 | 0.472 | 0.500 | 0.096 | 1.000 | 80.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/7.24/4.85/7.68/7.08/1.50/0.29 |
| Cursed Tayuya | 55.52 | Minor | 1.000 | 0.279 | 0.373 | 0.640 | 0.416 | 0.500 | 0.000 | 1.000 | 80.000 | PUBLISHED_UNSPECIFIED / NONE | 28.00/7.24/4.85/7.68/6.24/1.50/0.00 |
| Urashiki Ōtsutsuki | 55.04 | Minor | 1.000 | 0.533 | 0.373 | 0.100 | 0.376 | 0.500 | 0.000 | 1.000 | 95.000 | NORMAL / NONE | 28.00/13.85/4.85/1.20/5.63/1.50/0.00 |
| Reanimated Hidan | 41.73 | Minor | 0.000 | 0.533 | 0.723 | 0.640 | 0.620 | 0.500 | 0.000 | 2.000 | 95.000 | PUBLISHED_UNSPECIFIED / NONE | 0.00/13.85/9.40/7.68/9.30/1.50/0.00 |
| Christmas Mito | 37.50 | Minor | 0.000 | 0.687 | 0.373 | 0.240 | 0.620 | 0.500 | 0.365 | 1.000 | 110.000 | NORMAL / NONE | 0.00/17.87/4.85/2.88/9.30/1.50/1.09 |
| Uzumaki Naruko | 35.12 | Minor | 0.000 | 0.687 | 0.373 | 0.240 | 0.535 | 0.500 | 0.000 | 1.000 | 110.000 | PUBLISHED_UNSPECIFIED / NONE | 0.00/17.87/4.85/2.88/8.02/1.50/0.00 |
| Yugao Uzuki | 32.66 | Minor | 0.000 | 0.408 | 0.373 | 0.640 | 0.535 | 0.500 | 0.000 | 1.000 | 90.000 | PUBLISHED_UNSPECIFIED / NONE | 0.00/10.61/4.85/7.68/8.02/1.50/0.00 |
| Armored Jiraiya | 30.28 | Minor | 0.000 | 0.408 | 0.373 | 0.640 | 0.376 | 0.500 | 0.000 | 1.000 | 90.000 | PUBLISHED_UNSPECIFIED / NONE | 0.00/10.61/4.85/7.68/5.63/1.50/0.00 |
| 4-Tail Roshi | 29.52 | Minor | 0.000 | 0.606 | 0.373 | 0.240 | 0.302 | 0.500 | 0.000 | 1.000 | 100.000 | NORMAL / NONE | 0.00/15.75/4.85/2.88/4.54/1.50/0.00 |

### MAX · C_opening · Potenciación

| Ninja | Score | Banda experimental | Magnitud normalizada | Cobertura normalizada | Disponibilidad | Puntos locales / compatibles | Condicional | Receptores elegibles | Puntos M/C/A |
|---|---:|---|---:|---:|---:|---:|---|---:|---|
| Hayate&Yugao | 63.97 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 49.04/6.92/8.00 |
| Hinata the Last | 63.97 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 49.04/6.92/8.00 |
| Hiruko Sasori | 63.97 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 49.04/6.92/8.00 |
| Human Path Pain | 63.97 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 49.04/6.92/8.00 |
| Karin (Guyver) | 63.97 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 49.04/6.92/8.00 |
| Kawaki | 63.97 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 49.04/6.92/8.00 |
| Kusanagi Kyo | 63.97 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 49.04/6.92/8.00 |
| Kyūbi Minato | 63.97 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 49.04/6.92/8.00 |
| Legend Madara | 63.97 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 49.04/6.92/8.00 |
| Might Gai (Gate of Death) | 63.97 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 49.04/6.92/8.00 |
| Naruto (6-tails mode) | 63.97 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 49.04/6.92/8.00 |
| Pain Animal Path | 63.97 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 49.04/6.92/8.00 |
| Reanimated Deidara | 63.97 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 49.04/6.92/8.00 |
| Snow Sakura | 63.97 | High | 0.613 | 0.577 | 1.000 | 30 | No | 38/38 | 49.04/6.92/8.00 |
| Tsunade-Sakura (Summer) | 63.97 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 49.04/6.92/8.00 |
| Ōtsutsuki Isshiki | 63.97 | High | 0.613 | 0.577 | 1.000 | 30 | No | 39/39 | 49.04/6.92/8.00 |
| Uzumaki Naruko | 62.91 | Moderate | 0.613 | 0.489 | 1.000 | 30 | No | 21/38 | 49.04/5.87/8.00 |
| 6th Mizukage Chojuro | 61.29 | Moderate | 0.613 | 0.354 | 1.000 | 30 | Sí; no certifica mínimo incondicional | 38/38 | 49.04/4.25/8.00 |
| Armored Jiraiya | 60.74 | Moderate | 0.613 | 0.308 | 1.000 | 30 | Sí; no certifica mínimo incondicional | 37/38 | 49.04/3.69/8.00 |
| Otsutsuki Jigen | 52.65 | Moderate | 0.613 | 0.300 | 0.000 | 30 | Sí; no certifica mínimo incondicional | 37/39 | 49.04/3.60/0.00 |
| 5-tail Han | 46.73 | Moderate | 0.398 | 0.577 | 1.000 | 25 | No | 39/39 | 31.80/6.92/8.00 |
| Kamado Nezuko | 46.73 | Moderate | 0.398 | 0.577 | 1.000 | 25 | No | 38/38 | 31.80/6.92/8.00 |
| Natsu Dragneel | 46.73 | Moderate | 0.398 | 0.577 | 1.000 | 25 | No | 39/39 | 31.80/6.92/8.00 |
| Uzumaki Kushina (Summer) | 46.73 | Moderate | 0.398 | 0.577 | 1.000 | 25 | No | 38/38 | 31.80/6.92/8.00 |
| Warrior Sakura | 46.73 | Moderate | 0.398 | 0.577 | 1.000 | 25 | No | 39/39 | 31.80/6.92/8.00 |
| Uchiha Mikoto | 40.04 | Minor | 0.325 | 0.506 | 1.000 | 20 | No | 28/38 | 25.97/6.07/8.00 |
| Hyakki Sasori | 37.66 | Minor | 0.325 | 0.308 | 1.000 | 20 | Sí; no certifica mínimo incondicional | 37/38 | 25.97/3.69/8.00 |
| Cyber Naruto | 33.87 | Minor | 0.248 | 0.501 | 1.000 | 15 | No | 28/39 | 19.85/6.02/8.00 |
| Christmas Mito | 32.10 | Minor | 0.248 | 0.354 | 1.000 | 15 | Sí; no certifica mínimo incondicional | 38/38 | 19.85/4.25/8.00 |
| Susano Itachi&Sasuke | 31.60 | Minor | 0.248 | 0.313 | 1.000 | 15 | Sí; no certifica mínimo incondicional | 38/39 | 19.85/3.75/8.00 |
| Gekko Hayate | 31.45 | Minor | 0.248 | 0.300 | 1.000 | 15 | Sí; no certifica mínimo incondicional | 37/39 | 19.85/3.60/8.00 |
| Cursed Tayuya | 31.39 | Minor | 0.248 | 0.295 | 1.000 | 15 | Sí; no certifica mínimo incondicional | 36/38 | 19.85/3.54/8.00 |
| Shizuka | 27.72 | Minor | 0.175 | 0.479 | 1.000 | 10 | No | 17/38 | 13.97/5.74/8.00 |
| Hinata (Soccer Star) | 21.63 | Minor | 0.126 | 0.293 | 1.000 | 5 | Sí; no certifica mínimo incondicional | 39/39 | 10.11/3.52/8.00 |

## Experimentos de evolución

Cambios de todos los candidatos y referencias: JSON. Se muestran cambios de banda existentes y todos los sintéticos.

### APPLICATION · three_four_global_110_120

Mediana Score: 62.372 → 61.959; Q3: 64.520 → 65.562.

| Ninja | Score anterior | Score nuevo | Δ | Banda anterior → nueva |
|---|---:|---:|---:|---|
| SYNTH global4-120 | — | 79.53 | — | nuevo → Very High |
| SYNTH global3-110 | — | 77.31 | — | nuevo → Very High |
| Indra&Ashura | 67.58 | 66.96 | -0.63 | Very High → High |
| Xmas Temari | 63.10 | 62.65 | -0.46 | High → Moderate |
| Uchiha Mikoto | 59.88 | 59.50 | -0.38 | Moderate → Minor |

### APPLICATION · new_rate_cohort

Mediana Score: 62.372 → 60.920; Q3: 64.520 → 65.576.

| Ninja | Score anterior | Score nuevo | Δ | Banda anterior → nueva |
|---|---:|---:|---:|---|
| SYNTH rate-150-5 | — | 77.93 | — | nuevo → Very High |
| SYNTH rate-130-4 | — | 77.31 | — | nuevo → Very High |
| SYNTH rate-120-2 | — | 76.65 | — | nuevo → Very High |
| SYNTH rate-120-3 | — | 76.65 | — | nuevo → Very High |
| SYNTH rate-110-0 | — | 74.65 | — | nuevo → Very High |
| SYNTH rate-110-1 | — | 74.65 | — | nuevo → Very High |
| Mitarashi Anko | 71.59 | 69.66 | -1.94 | Very High → High |
| Orochimaru from Boruto | 70.71 | 69.02 | -1.69 | Very High → High |
| Kimono Kurenai | 70.05 | 68.52 | -1.53 | Very High → High |
| Indra&Ashura | 67.58 | 65.58 | -2.01 | Very High → High |
| Utakata | 63.38 | 62.32 | -1.06 | High → Moderate |
| Orochimaru (Akatsuki) | 64.20 | 62.13 | -2.07 | High → Moderate |
| Uzumaki Menma | 63.52 | 61.48 | -2.04 | High → Moderate |
| Xmas Temari | 63.10 | 61.04 | -2.06 | High → Moderate |
| Hades | 59.74 | 59.43 | -0.31 | Minor → Moderate |
| Warlord Sakura | 60.97 | 59.22 | -1.75 | Moderate → Minor |
| 6th Mizukage Chojuro | 60.68 | 58.93 | -1.75 | Moderate → Minor |
| Uchiha Mikoto | 59.88 | 58.12 | -1.75 | Moderate → Minor |

### APPLICATION · direct_global

Mediana Score: 62.372 → 62.166; Q3: 64.520 → 65.922.

| Ninja | Score anterior | Score nuevo | Δ | Banda anterior → nueva |
|---|---:|---:|---:|---|
| SYNTH direct-global3 | — | 84.93 | — | nuevo → Very High |
| SYNTH direct-global2 | — | 81.87 | — | nuevo → Very High |
| Indra&Ashura | 67.58 | 67.27 | -0.32 | Very High → High |
| SYNTH direct-global1-slow | — | 66.97 | — | nuevo → High |
| Utakata | 63.38 | 63.07 | -0.32 | High → Moderate |
| Xmas Temari | 63.10 | 62.85 | -0.25 | High → Moderate |
| Uchiha Mikoto | 59.88 | 59.76 | -0.11 | Moderate → Minor |

### APPLICATION · isolated_rate_extreme

Mediana Score: 62.372 → 62.276; Q3: 64.520 → 64.665.

| Ninja | Score anterior | Score nuevo | Δ | Banda anterior → nueva |
|---|---:|---:|---:|---|
| Hades | 59.74 | 59.92 | +0.18 | Minor → Moderate |
| Uchiha Mikoto | 59.88 | 59.90 | +0.02 | Moderate → Minor |
| SYNTH rate10000-limited-cleanable | — | 39.75 | — | nuevo → Minor |

### APPLICATION · isolated_attempt_extreme

Mediana Score: 62.372 → 62.462; Q3: 64.520 → 64.500.

| Ninja | Score anterior | Score nuevo | Δ | Banda anterior → nueva |
|---|---:|---:|---:|---|
| SYNTH 100-attempts-cleanable | — | 35.07 | — | nuevo → Minor |

### BOOST · boost35_40_50

Mediana Score: 60.565 → 60.332; Q3: 63.366 → 60.332.

| Ninja | Score anterior | Score nuevo | Δ | Banda anterior → nueva |
|---|---:|---:|---:|---|
| SYNTH boost35_40_50:2 | — | 75.77 | — | nuevo → Very High |
| SYNTH boost35_40_50:1 | — | 73.55 | — | nuevo → Very High |
| SYNTH boost35_40_50:0 | — | 71.80 | — | nuevo → Very High |
| 5-tail Han | 47.20 | 46.69 | -0.51 | Moderate → Minor |
| Kamado Nezuko | 47.20 | 46.69 | -0.51 | Moderate → Minor |
| Natsu Dragneel | 47.20 | 46.69 | -0.51 | Moderate → Minor |
| Uzumaki Kushina (Summer) | 47.20 | 46.69 | -0.51 | Moderate → Minor |
| Warrior Sakura | 47.20 | 46.69 | -0.51 | Moderate → Minor |

### BOOST · many_boost40_ties

Mediana Score: 60.565 → 63.685; Q3: 63.366 → 63.685.

| Ninja | Score anterior | Score nuevo | Δ | Banda anterior → nueva |
|---|---:|---:|---:|---|
| SYNTH many_boost40_ties:0 | — | 63.69 | — | nuevo → High |
| SYNTH many_boost40_ties:1 | — | 63.69 | — | nuevo → High |
| SYNTH many_boost40_ties:10 | — | 63.69 | — | nuevo → High |
| SYNTH many_boost40_ties:11 | — | 63.69 | — | nuevo → High |
| SYNTH many_boost40_ties:12 | — | 63.69 | — | nuevo → High |
| SYNTH many_boost40_ties:13 | — | 63.69 | — | nuevo → High |
| SYNTH many_boost40_ties:14 | — | 63.69 | — | nuevo → High |
| SYNTH many_boost40_ties:15 | — | 63.69 | — | nuevo → High |
| SYNTH many_boost40_ties:16 | — | 63.69 | — | nuevo → High |
| SYNTH many_boost40_ties:17 | — | 63.69 | — | nuevo → High |
| SYNTH many_boost40_ties:18 | — | 63.69 | — | nuevo → High |
| SYNTH many_boost40_ties:19 | — | 63.69 | — | nuevo → High |
| SYNTH many_boost40_ties:2 | — | 63.69 | — | nuevo → High |
| SYNTH many_boost40_ties:20 | — | 63.69 | — | nuevo → High |
| SYNTH many_boost40_ties:21 | — | 63.69 | — | nuevo → High |
| SYNTH many_boost40_ties:22 | — | 63.69 | — | nuevo → High |
| SYNTH many_boost40_ties:23 | — | 63.69 | — | nuevo → High |
| SYNTH many_boost40_ties:24 | — | 63.69 | — | nuevo → High |
| SYNTH many_boost40_ties:25 | — | 63.69 | — | nuevo → High |
| SYNTH many_boost40_ties:26 | — | 63.69 | — | nuevo → High |
| SYNTH many_boost40_ties:27 | — | 63.69 | — | nuevo → High |
| SYNTH many_boost40_ties:28 | — | 63.69 | — | nuevo → High |
| SYNTH many_boost40_ties:29 | — | 63.69 | — | nuevo → High |
| SYNTH many_boost40_ties:3 | — | 63.69 | — | nuevo → High |
| SYNTH many_boost40_ties:30 | — | 63.69 | — | nuevo → High |
| SYNTH many_boost40_ties:31 | — | 63.69 | — | nuevo → High |
| SYNTH many_boost40_ties:32 | — | 63.69 | — | nuevo → High |
| SYNTH many_boost40_ties:33 | — | 63.69 | — | nuevo → High |
| SYNTH many_boost40_ties:34 | — | 63.69 | — | nuevo → High |
| SYNTH many_boost40_ties:35 | — | 63.69 | — | nuevo → High |
| SYNTH many_boost40_ties:36 | — | 63.69 | — | nuevo → High |
| SYNTH many_boost40_ties:37 | — | 63.69 | — | nuevo → High |
| SYNTH many_boost40_ties:38 | — | 63.69 | — | nuevo → High |
| SYNTH many_boost40_ties:39 | — | 63.69 | — | nuevo → High |
| SYNTH many_boost40_ties:4 | — | 63.69 | — | nuevo → High |
| SYNTH many_boost40_ties:5 | — | 63.69 | — | nuevo → High |
| SYNTH many_boost40_ties:6 | — | 63.69 | — | nuevo → High |
| SYNTH many_boost40_ties:7 | — | 63.69 | — | nuevo → High |
| SYNTH many_boost40_ties:8 | — | 63.69 | — | nuevo → High |
| SYNTH many_boost40_ties:9 | — | 63.69 | — | nuevo → High |
| Hayate&Yugao | 63.37 | 45.03 | -18.33 | High → Moderate |
| Hinata the Last | 63.37 | 45.03 | -18.33 | High → Moderate |
| Hiruko Sasori | 63.37 | 45.03 | -18.33 | High → Moderate |
| Human Path Pain | 63.37 | 45.03 | -18.33 | High → Moderate |
| Karin (Guyver) | 63.37 | 45.03 | -18.33 | High → Moderate |
| Kawaki | 63.37 | 45.03 | -18.33 | High → Moderate |
| Kusanagi Kyo | 63.37 | 45.03 | -18.33 | High → Moderate |
| Kyūbi Minato | 63.37 | 45.03 | -18.33 | High → Moderate |
| Legend Madara | 63.37 | 45.03 | -18.33 | High → Moderate |
| Might Gai (Gate of Death) | 63.37 | 45.03 | -18.33 | High → Moderate |
| Naruto (6-tails mode) | 63.37 | 45.03 | -18.33 | High → Moderate |
| Pain Animal Path | 63.37 | 45.03 | -18.33 | High → Moderate |
| Reanimated Deidara | 63.37 | 45.03 | -18.33 | High → Moderate |
| Snow Sakura | 63.37 | 45.03 | -18.33 | High → Moderate |
| Tsunade-Sakura (Summer) | 63.37 | 45.03 | -18.33 | High → Moderate |
| Ōtsutsuki Isshiki | 63.37 | 45.03 | -18.33 | High → Moderate |
| Uzumaki Naruko | 61.78 | 44.64 | -17.13 | Moderate → Minor |
| 6th Mizukage Chojuro | 59.35 | 40.77 | -18.59 | Moderate → Minor |
| Armored Jiraiya | 58.52 | 40.75 | -17.77 | Moderate → Minor |
| 5-tail Han | 47.20 | 36.94 | -10.26 | Moderate → Minor |
| Kamado Nezuko | 47.20 | 36.94 | -10.26 | Moderate → Minor |
| Natsu Dragneel | 47.20 | 36.94 | -10.26 | Moderate → Minor |
| Uzumaki Kushina (Summer) | 47.20 | 36.94 | -10.26 | Moderate → Minor |
| Warrior Sakura | 47.20 | 36.94 | -10.26 | Moderate → Minor |
| Otsutsuki Jigen | 51.38 | 33.73 | -17.65 | Moderate → Minor |

### BOOST · isolated_local5000

Mediana Score: 60.565 → 60.872; Q3: 63.366 → 62.451.

| Ninja | Score anterior | Score nuevo | Δ | Banda anterior → nueva |
|---|---:|---:|---:|---|
| SYNTH isolated_local5000:0 | — | 80.56 | — | nuevo → High |
| 5-tail Han | 47.20 | 47.04 | -0.17 | Moderate → Minor |
| Kamado Nezuko | 47.20 | 47.04 | -0.17 | Moderate → Minor |
| Natsu Dragneel | 47.20 | 47.04 | -0.17 | Moderate → Minor |
| Uzumaki Kushina (Summer) | 47.20 | 47.04 | -0.17 | Moderate → Minor |
| Warrior Sakura | 47.20 | 47.04 | -0.17 | Moderate → Minor |

## Cohortes planas/pequeñas

| Caso | Intervalo Score | Distribución de bandas |
|---|---|---|
| all_tied_30 | 64.948–64.948 | {'Moderate': 30} |
| small_three | 64.948–64.948 | {'Unbanded': 3} |
| small_eight | 64.948–64.948 | {'Moderate': 8} |
| low_dispersion | 64.946–64.951 | {'Moderate': 30} |

## Sensibilidad de parámetros (B)

| Prior contraste numérico | Prior contraste Score | Fronteras alternativas | Bandas App cambiadas | Bandas Boost cambiadas |
|---|---|---|---:|---:|
| 0.025 | 0.005 | base | 3 | 0 |
| 0.025 | 0.01 | base | 1 | 0 |
| 0.025 | 0.02 | base | 4 | 0 |
| 0.05 | 0.005 | base | 2 | 0 |
| 0.05 | 0.01 | base | 0 | 0 |
| 0.05 | 0.02 | base | 3 | 0 |
| 0.1 | 0.005 | base | 6 | 0 |
| 0.1 | 0.01 | base | 4 | 0 |
| 0.1 | 0.02 | base | 6 | 0 |
| base | base | (0.2, 0.6, 0.8, 0.93) | 8 | 4 |
| base | base | (0.35, 0.6, 0.8, 0.93) | 0 | 0 |
| base | base | (0.35, 0.65, 0.85, 0.95) | 6 | 0 |
