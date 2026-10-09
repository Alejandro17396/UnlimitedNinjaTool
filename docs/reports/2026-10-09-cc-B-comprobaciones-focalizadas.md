# B — comprobaciones finales antes de integrar bandas

> Revisión posterior: Application B v6 se mantiene provisionalmente aprobado. La separación
> estadística AVAILABLE/POTENTIAL de Boost fue rechazada y queda sustituida por la
> [propuesta de referencia común](2026-10-09-cc-boost-referencia-comun-propuesta.md).
> Las cifras y pruebas siguientes se conservan como historial B v6, no como política Boost vigente.

2026-10-09. **B aprobado como punto de partida; ajustes v6 propuestos, no integrados. Sin commit.**

Las tres comprobaciones son satisfactorias con los ajustes descritos abajo. Recomiendo B con
focos homogéneos de ambos mecanismos, complemento sin dilución, cola robusta y poblaciones
separadas de Boost; además, suavizado local numérico por el artefacto de empates detectado.
Los pesos aprobados, la mezcla 70/30, contracción, referencias MAX y fronteras centrales no cambian.

El [anexo generado de resultados](2026-10-09-cc-B-comprobaciones-resultados.md) contiene todos
los aplicadores/apoyos BASE/MAX, comparación contra B original, sintéticos y sensibilidad.
La herramienta nueva reutiliza el simulador v4 sin modificarlo. No cambia Rust/Tauri/frontend,
los datos del Hito A, las traducciones pendientes ni perfiles personales.

## 1. DIRECT puede ser el foco principal

Se evalúan subconjuntos **homogéneos por mecanismo** de una misma habilidad/variante/contexto:
RATE_BASED y DIRECT. Cada OR se mantiene completo; no se elige su rama favorable. Los estados
ignorados por el foco continúan en `skill_applications`, con duración, selector, proc y procedencia.
Los restantes pueden aportar X, sin coincidir con aplicaciones principales.

| Skill sintética | Foco elegido | Score / banda |
|---|---|---|
| DIRECT global + RATE limitado | DIRECT; tasa ausente | 69,49 / Very High |
| DIRECT limitado + RATE global | RATE_BASED 90 | 62,66 / High |
| DIRECT global + RATE limitado con proc35 | DIRECT; complemento de masa 0,35 | 68,80 / Very High |
| DIRECT limitado con proc35 + RATE global | RATE_BASED 90 | 62,13 / High |
| Dos DIRECT globales + RATE limitado | DIRECT; dos intentos principales | 77,64 / Exceptional |
| DIRECT solo Water + RATE limitado | DIRECT cualificado; potencial contextual | 61,75 / Moderate |

**X conserva presupuesto en DIRECT aunque valga cero.** Su 3% se incluye entre los pesos
aplicables al redistribuir la tasa ausente; antes se retiraba X en DIRECT exclusivo. Así, añadir
un complemento débil no introduce de repente un denominador mayor y reduce el Score anterior.
Se evalúa también una frontera de complementos completos, incluida la opción vacía: un añadido
limpiable no diluye la calidad media de un complemento existente. Con referencia fija, la
capacidad anterior siempre sigue disponible. Si cambia el pool, sí puede cambiar su banda.

No se combinan mecanismos en una falsa tasa mixta. Un OR futuro RATE_BASED/DIRECT, un mecanismo
UNKNOWN o un proc de alcance desconocido quedan documentados sin puntuación inferida de esa
variante. Los nueve grupos OR reales pasan las pruebas: Baryon conserva dos intentos; Kurotsuchi
dos grupos independientes, cuatro aplicaciones nominales. Hotaru conserva su único proc35.

## 2. Exceptional alcanzable y robusto

El B original dejaba los sintéticos equilibrados en Very High: el contraste global del Score
amortiguaba su percentil máximo hasta ≈0,919, por debajo de 0,93 aunque superasen la cerca de Tukey
y todos los vetos de estabilidad. Aumentar su capacidad no podía superar ese techo de la población.

Propuesta: conservar el contraste para las bandas centrales y verificar la **cola robusta**
con percentil contraído por tamaño, sin la segunda amortiguación global:

`p_tail = (n · midrank(Score) + 1,5)/(n+3)`.

Exceptional exige simultáneamente `p_tail≥0,93`, `Score>Q3+1,5·IQR` con IQR positivo, distancia a
Q3 mayor que `ε·|mediana Score|` (ε=1% ya propuesto) y peor percentil al retirar un bloque ≥0,80.
Mantiene el veto Very High ≥0,60. No requiere cuatro CC, una tasa concreta, ningún nombre ni
llenar la banda. El requisito de contraste de cola evita convertir diferencias diminutas en
excepcionalidad solo por ordenarlas. No se cambian las ponderaciones ni se recalcula Speed final.

| Skill/contexto sintético completo | Resultado v6 | Estabilidad mínima |
|---|---|---:|
| Cuatro intentos globales no limpiables, tasa130, growth90, Speed180 previo | 79,69 / Exceptional | 0,9608 |
| Seis intentos globales no limpiables, tasa180, misma iniciativa coherente | 81,43 / Exceptional | 0,9608 |
| Pico equilibrado sobre catálogo con cinco nuevos pares fuertes | 83,34 / Exceptional | Ver anexo/JSON |
| Tasa10000, un intento limitado limpiable | 36,57 / Minor | Veto conservado |
| Cien intentos limitados limpiables, vector agregado de estrés | 36,35 / Minor | Veto conservado |

La frontera puede destacar tres/cuatro intentos de los cuatro/seis y conservar uno/dos como
complementos; las skills siguen intentando sus cuatro/seis aplicaciones. No son fórmulas de
victoria ni valores del juego inventados: declaraciones TEST_ONLY en poblaciones temporales.
Con tres candidatos queda Unbanded. Treinta idénticos empatan en Moderate; añadirles un pico
no fuerza Exceptional cuando IQR=0. En una cohorte ya fuerte se alcanza si sigue siendo una
cola equilibrada; no por el mero hecho de superar individualmente a un compañero.

## 3. Boost disponible y potencial

**Se separan tanto las referencias de componentes como las de Score**:

- AVAILABLE: 25 fuentes MAX / 23 BASE, con puntos compatibles previos a skill en un testigo real.
  La naturaleza seleccionable del receptor es preparable, no una dependencia del rival.
- POTENTIAL: nueve fuentes MAX / siete BASE; selector rival restringido o activación por evento.
  Tiene comparación propia; su banda no certifica un mínimo disponible. No comparte una escala
  numérica intercambiable con AVAILABLE.

Hinata the Last mantiene +30 Fire/Water/Wind, High disponible para receptor compatible.
Soccer Star conserva −5 al enemigo con mayor resistencia, Minor **potencial**, sin +5 universal.
Su +5 de resistencia aliada sigue siendo Anti-Control y no entra aquí. Jigen es Moderate
potencial: −30 a Assaulters mediante Upwind tras Normal Attack; disponibilidad de apertura cero.
Los otros siete casos restringidos figuran con sus selectores y evidencias en JSON/anexo.

Añadir una reducción local condicionada 5000 no modifica **ninguna referencia, Score o banda**
de AVAILABLE. Ninguna fila POTENTIAL satisface el predicado de mínimo disponible, ni siquiera
Minor. AVAILABLE tampoco garantiza utilidad para cualquier dealer: necesita el receptor
RATE_BASED compatible y la etapa/build del testigo, que la integración deberá conservar.

Consecuencia visible de separar cohortes: los cinco +25 disponibles pasan de Moderate a Minor
frente a una población disponible dominada por +30. No se fuerza +25 Moderate para recuperar
el borrador; eso contradiría la clasificación relativa. Los +30 con cobertura completa de
aplicadores compatibles conservan High; los destinatarios restringidos conservan su componente
de cobertura, sin recibir automáticamente la misma banda por aportar también 30 puntos.

## 4. Sensibilidad y comparación de bandas

Se detectó un artefacto: `90→90,001` para Indra & Ashura subía Score ≈2,4828 con el midrank duro
por romper un grupo empatado. Se propone suavizar **solo los rangos numéricos**, preservando
midrank exacto en categorías y en las bandas de Score:

`q_h(x)=media clamp(0,5+(x-v)/(2h),0,1)`, `h=τ·|mediana|`, τ=5% ya usado.

Si la mediana es cero, la escala es la mediana positiva; una población constante permanece
neutral. Se mantienen contracción y mezcla 70/30 posteriores. Empates reales conservan el
mismo valor, la función es monótona e invariante a unidades y una diferencia pequeña produce
una diferencia pequeña. Es un parámetro estadístico, no precisión ni tolerancia del juego.

Con v6, ese cambio aislado produce como máximo ≈0,000572 puntos de Score y **cero cambios de
banda**. Perturbar todas las tasas +0,001 tampoco cambia bandas. El suavizado aislado no cambia
bandas actuales frente a v5; el anexo incluye esa ablación reproducible.

Incorporar un aplicador casi idéntico a Shikamaru cambia tres etiquetas una sola banda: Shikamaru
Exceptional→Very High, Baryon Very High→High y Mitsuki Moderate→Minor; cambio máximo de Score
≈0,296. Es cambio real de población/frecuencia junto a fronteras, no un salto de magnitud por
0,001 puntos. Las bandas discretas conservan esa sensibilidad cerca de sus límites: no se añade
histéresis dependiente del historial ni se promete invariancia al añadir candidatos.

**B original→v6, MAX y BASE:** Nezuko y Shikamaru Very High→Exceptional por el criterio de cola;
Mitsuki Minor→Moderate por la distribución reordenada; Utakata Moderate→Minor por reservar X en
DIRECT. Las demás bandas de Aplicación se conservan. Separar Boost cambia cinco disponibles
y seis potenciales MAX (cuatro BASE); sus nombres y motivos de contexto están en el anexo.

## 5. Validación y recomendación para aprobar

Las pruebas focalizadas verifican DIRECT principal, complemento disjunto, proc único, adición
monótona con referencia fija, nueve OR, variantes, Exceptional equilibrado, extremos aislados,
cohortes pequeñas/empatadas, mínimos Boost, inmunidad de referencias disponibles a potenciales
y suavizado continuo. **16 pruebas focalizadas y 16 originales v4: 32 superadas.**
Dos ejecuciones finales produjeron JSON idénticos byte a byte, SHA-256
`0d88940537e108f496eb36bfa4c9671d3e30d9fb7a6ff11a987409af7452bd1c`.
Se comprobaron igualdad exacta de AVAILABLE tras añadir el extremo condicionado y preservación
de resultados al filtrar Full Catalogue. La auditoría de alcance y hashes está en
`scratchpad/control-b/cc-focal-validation.json`: ningún diff previo cambió fuera de las notas de
continuidad, índice Git vacío y HEAD conservado en `5442c532700a3c3d359fc352236b6be895eec205`.

Recomiendo aprobar **B con estos ajustes generales v6**, haciendo explícito que aparecen dos
Exceptional reales y que los +25 cambian al separar las poblaciones. El coste exponencial de
fronteras sigue siendo una limitación técnica para futuras skills enormes: habrá que cachear o
podar subconjuntos dominados de forma exacta. No se aprueba implícitamente la semántica de OR
mixtos, probabilidades finales, Fury, counters hipotéticos o simulación de velocidad.

Referencia MAX compartida permanece. El experimento verifica Full Catalogue y Selected Period
desde 2023; filtrado Full conserva Scores/bandas de su referencia completa. Current sigue
necesitando un testigo real resuelto por Rust: este diagnóstico contiene BASE/MAX y no se
fabrican datos de Current ni se leen bases personales.

Reproducción (carpetas de salida nuevas):

```powershell
python tools/analyse-mechanical-cc-focal.py target/cc-focal-rerun
python tools/analyse-mechanical-cc-focal.py target/cc-focal-hard-rerun --hard-midrank
python tools/report-mechanical-cc-focal.py target/cc-focal-rerun/focal.json target/cc-focal-hard-rerun/focal.json docs/reports/2026-10-09-cc-B-comprobaciones-resultados.md
python tools/test_mechanical_cc_focal.py -v
python tools/test_mechanical_cc_adaptive.py -v
```

Salida revisada: `target/cc-focal-v6-final-20261009/focal.json`; ablación en
`target/cc-focal-v6-hard-midrank-20261009/focal.json`. Los sintéticos nunca entran en Intake,
catálogo, SQLite ni perfiles de usuario. No se han integrado bandas ni hecho commit.
