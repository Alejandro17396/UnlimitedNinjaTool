# CC Boost — referencia común y mínimos contextuales

2026-10-09. Propuesta experimental `cc-boost-unified-B-v8-experiment-20261009`, pendiente de aprobación. No integrada en Rust/Tauri/frontend. CC Application B v6 se conserva sin cambios.

La recomendación es una única referencia MAX de **34 potenciadores**, con banda general y comprobación contextual de compatibilidad independientes. AVAILABLE/POTENTIAL dejan de definir poblaciones o bandas: sus condiciones originales permanecen en la procedencia. Resultado MAX: **16 High, 9 Moderate y 9 Minor**; no se fuerza Very High ni Exceptional. BASE contiene 30 candidatos y utiliza esas mismas referencias MAX.

El [inventario generado](2026-10-09-cc-boost-referencia-comun-resultados.md) muestra los 34 MAX y los 30 BASE, componentes, Score, bandas anteriores y condiciones. El JSON detallado está en `target/cc-boost-unified-v8-validated-final-20261009/unified-boost.json`. Se obtiene del diagnóstico real de Rust del paquete, no de puntuaciones escritas por nombre.

## 1. Magnitud y población homogénea

La equivalencia nominal está confirmada por el usuario en la explicación original de Control: reducir CC Resistance enemiga 20/30 puntos equivale a incrementar Control Rate del aplicador esos mismos puntos. Se utiliza **únicamente para un intento RATE_BASED compatible sobre el objetivo alcanzado**. No implica beneficio global, una fórmula de probabilidad final ni mejora de DIRECT.

La inspección de `crates/application/src/mechanical_cc.rs` confirma el tratamiento de tasas nominales y aportes propios aplicables, y la compatibilidad RATE_BASED/selector. El motor no demuestra mediante simulación una probabilidad final; la regla del juego procede de la confirmación del usuario. La etiqueta `%` de un original, por sí sola, no prueba equivalencia de unidades.

Los 34 aportes actuales son puntos nominales confirmados de `stat:control_rate` o `stat:control_resistance`. Por eso M utiliza una referencia común. Se conserva `ALLY_CONTROL_RATE_UP` o `ENEMY_CC_RES_DOWN`, destinatarios, fuentes y condiciones. Un multiplicador relativo futuro de unidad desconocida queda **Unbanded**, con incertidumbre, sin crear un pequeño grupo privilegiado ni contaminar las referencias de puntos. Hará falta documentar su medida antes de darle una banda comparable.

Una fuente aporta una observación por componente y un Score final, con un testigo coherente. Distintos testigos no se suman; se selecciona uno completo. Las referencias marginales describen máximos por atributo/fuente, pero la puntuación nunca combina esos máximos en un candidato ficticio. Los 34 actuales tienen una ruta cada uno. La extracción experimental rechaza combinar selectores enemigos diferentes en un mismo testigo: una futura fuente con varias cláusulas necesitará testigos declarativos separados o una combinación expresamente demostrada.

## 2. Medida propuesta

Se conservan los pesos principales B: `S = 100 × (0,65 M + 0,25 C + 0,10 A)`.

| Componente | Medida | Interpretación y límite |
|---|---|---|
| M | Puntos nominales compatibles, normalizados | Una magnitud sobre un intento compatible; no porcentajes finales ni suma de aportes incompatibles. |
| C·50% | Fracción de otros aplicadores RATE_BASED compatibles del catálogo | Reutiliza receptores/builds del diagnóstico Rust. Permite preparar la naturaleza; conserva restricciones de rol/género y coincidencia de objetivos. No supone que esos aliados estén en una formación concreta. |
| C·25% | Amplitud lógica del predicado enemigo | Cardinalidad admitida entre 3 roles × 2 géneros × 6 naturalezas canónicas. No es frecuencia del meta, probabilidad de encontrar un enemigo ni proporción del equipo. Un buff aliado compatible no restringe este eje enemigo. |
| C·12,5% | Extensión del selector | Categorías SINGLE, MULTIPLE, ALL; ALL significa todos los elegibles, no necesariamente toda la formación. No inventa tamaños de equipo. |
| C·12,5% | Existencia estructural de objetivo G | Propiedad lógica 0/1, separada de la extensión y del tiempo. Un Assaulter o Supporter existe; un Vanguard no está garantizado. HIGHEST sin otras restricciones encuentra un enemigo. |
| A | Disponible antes de la habilidad, 0/1 | Mide exclusivamente temporalidad. Un efecto posterior a Normal Attack no gana disponibilidad inicial porque su objetivo exista. |

Los cuatro subpesos de C son **parámetros de producto propuestos**, no propiedades del juego. Limitan el crédito por mera existencia de objetivo a 3,125 puntos del Score total. Compatibilidad del receptor, amplitud, extensión y existencia responden a preguntas distintas; están correlacionadas, por lo que se mantienen dentro de un único presupuesto C, sin añadir bonificaciones fuera de él.

Ejemplos de amplitud: Fire y NONE admiten 1/6; Fire/Earth/Wind, 3/6; Female, 1/2; Assaulter y Vanguard, 1/3. La regla confirmada de formación diferencia sus G, no su amplitud. Assaulter AND Fire no tiene G=1: la formación garantiza el rol, no esa naturaleza. Predicados de identidad/grupo sin una amplitud demostrable conservan incertidumbre en lugar de recibir una frecuencia inventada.

La naturaleza aliada es preparable cuando existe un build compatible confirmado; no garantiza todas las builds. El propio bonus del candidato pertenece a Application: Boost mantiene el ámbito de **otros aliados** aprobado en la adaptación estructural.

## 3. Normalización y bandas

Todos los componentes y Scores finales toman sus referencias del mismo pool MAX, sin separar disponibilidad. Se reutiliza la normalización B v6: ECDF numérica suavizada con ancho `h=0,05×mediana`, contracción por tamaño `(nq+1,5)/(n+3)`, contracción por contraste `IQR/(IQR+0,05×|mediana|)` y mezcla 70% rango/30% `x/(x+mediana)`. Se conserva el manejo existente de mediana cero y empates. Extensión usa midrank categórico; G y A son propiedades lógicas, sin inferir prevalencias enemigas.

BASE se puntúa contra MAX. CURRENT deberá usar su testigo Rust actual contra MAX; aquí no se lee ningún perfil personal ni se fabrica una observación CURRENT. Full Catalogue filtra candidatos sin cambiar las referencias; Selected Period recompone **un único pool** MAX del periodo. La prueba desde 2023 contiene 22 candidatos: referencia 34 en Full Catalogue y 22 en Selected Period.

**Ajuste propuesto solo para Boost:** suavizar también el rango del Score final. El midrank duro original promovía un nuevo +30,001 a Very High por superar un gran empate de +30. Con `hS=0,01×|mediana(S)|`:

```text
q(S) = promedio clamp(0,5 + (S−Sj)/(2hS), 0, 1)
r(S) = (nq(S)+1,5)/(n+3)
p(S) = 0,5 + IQR(S)/(IQR(S)+0,01|mediana(S)|) × (r(S)−0,5)
```

Se mantienen fronteras estadísticas 0,35/0,60/0,80/0,93 y los controles B v6 de estabilidad: Very High requiere rango mínimo 0,60 al retirar cada bloque M/C/A; Exceptional exige cola 0,93, superar `Q3+1,5IQR`, separación significativa y estabilidad 0,80. No hay requisitos fijos por magnitud o ninja. Cohortes de tres o menos quedan Unbanded; empates totales, Moderate. Las bandas reales BASE/MAX no cambian entre la ablación dura y la suavizada; cambia el sintético casi empatado, de Very High a High. Application continúa usando su política B v6 intacta.

## 4. Nueve casos restringidos y comparación con Hinata

| Ninja | Aporte real | B v6 → común | Score común | Condición para acreditar contribución |
|---|---|---|---:|---|
| Hinata the Last | +30 Water/Wind/Fire aliados | High → High | 64,301 | Build aliada compatible y una aplicación RATE_BASED. |
| 6th Mizukage Chojuro | −30 Fire enemigos | Very High → Moderate | 60,506 | Enemigo Fire alcanzable por el CC aliado. No garantiza objetivo. |
| Armored Jiraiya | −30 Female enemigas | High → Moderate | 60,202 | Enemiga Female alcanzable. Amplitud mayor que Fire, pero menos receptores RATE compatibles reales. |
| Otsutsuki Jigen | −30 Assaulters tras Normal Attack | Moderate → Moderate | 52,563 | Objetivo existe; debuff debe estar activo. A=0 en apertura. |
| Hyakki Sasori | −20 NONE enemigos | High → Minor | 41,098 | Enemigo NONE alcanzable. |
| Gekko Hayate | −15 Assaulters enemigos | Minor → Minor | 38,842 | Puede acreditarse con CC global RATE; no exige Vanguard ni una naturaleza rival. |
| Cursed Tayuya | −15 Assaulters enemigos | Minor → Minor | 38,834 | Misma garantía estructural; no es reducción global. |
| Christmas Mito | −15 Fire/Earth/Wind enemigos | Moderate → Minor | 37,143 | Predicado más amplio que Fire/NONE; todavía no garantiza objetivo. |
| Susano Itachi&Sasuke | −15 Vanguards enemigos | Moderate → Minor | 36,342 | Vanguard presente y alcanzable; puede no existir. |
| Hinata (Soccer Star) | −5 Highest CC Resistance enemigo | Minor → Minor | 31,231 | Un objetivo garantizado; CC global RATE lo cubre. No es +5 universal. |

Los +30 de Hinata y −30 de Chojuro reciben exactamente la misma M normalizada. La diferencia procede de C, dentro de referencias y bandas comunes. Soccer conserva SINGLE aunque su predicado sea amplio. Jigen conserva G=1 y A=0: no se confunden presencia y activación. Gekko/Tayuya no se excluyen por su antigua etiqueta POTENTIAL; su banda general sigue siendo Minor por la comparación estadística.

Cambian diez bandas MAX respecto a las dos referencias B v6: Chojuro, Jiraiya, Hyakki, Mito y Susano bajan; los cinco +25 de Han, Nezuko, Natsu, Kushina Summer y Warrior Sakura pasan de Minor a Moderate. Las cifras históricas de Score procedían de referencias diferentes: su diferencia numérica no representa una ganancia o pérdida de mecánicas.

## 5. Dominancia

Para beneficios equivalentes y contexto comparable, si la opción amplia incluye los casos de la restringida, con igual magnitud/unidad y restantes propiedades, sus medidas de receptores, amplitud, extensión, existencia y temporalidad no disminuyen. Cada normalizador es monótono en una referencia compartida, y todos los pesos son no negativos: **S(amplia) ≥ S(restringida)**.

El rango común del Score también es monótono. Al retirar cada bloque, la dominancia persiste; el mínimo de esos rangos y los controles de cola no pueden favorecer a la restringida sobre la amplia. Por tanto, su banda no puede ser superior manteniendo los demás componentes iguales. La prueba automática cubre 24 pares anidados en el catálogo ampliado y en un pool exclusivamente sintético. También verifica equivalencia global +30/−30 y la diferencia lógica Assaulter/Vanguard a igualdad de amplitud/extensión.

No se aplica este argumento a predicados no anidados como Female frente a Fire, ni se comparan ventajas locales con globales como si fueran iguales. La prueba exige la misma población de receptores comparable; las fracciones por fuente deben conservar su denominador explícito.

## 6. Mínimos y consultas: una banda, cuatro estados

Recomendación: el filtro combina **banda general ≥ mínimo** y **viabilidad demostrada del testigo bajo el contexto**, sin recalcular una segunda banda por condiciones. El experimento distingue:

- **CONFIRMED:** existe al menos un intento RATE_BASED aliado al que el aporte nominal puede beneficiar, y selector/build/temporalidad están demostrados. No certifica que el CC entre ni beneficio en toda la formación.
- **CONDITIONAL:** falta elegir aplicador/build, confirmar composición rival, coincidencia de objetivos o activación. Conserva banda y explicación; no cumple automáticamente un mínimo confirmado.
- **NO:** banda insuficiente, receptor exclusivamente DIRECT, build incompatible, selectores disjuntos o ausencia comprobada de objetivos.
- **UNKNOWN:** contexto enemigo inválido o insuficiente para una prueba fiable. No se inventa resolución de eventos, HP ni desempates.

Sin contexto receptor, la tarjeta describe capacidad potencial y permite elegir un aplicador compatible. Un buscador de mínimo **confirmado** utiliza ese testigo; los condicionales pueden mostrarse mediante una opción explícita, con la condición en «Por qué», sin otra clasificación estadística. Una consulta basada solo en banda general debe indicarlo como capacidad comparativa, no prometer disponibilidad para la formación del usuario.

Con un aplicador global RATE compatible, Gekko, Tayuya y Soccer acreditan mínimo Minor por las reglas estructurales. No acreditan High, porque su banda general no llega a High. Un aplicador dirigido solo a Supporters no aprovecha el debuff Assaulter; uno aleatorio limitado no demuestra coincidencia con HIGHEST. Hinata no mejora DIRECT ni una build Earth fuera del selector. Jigen necesita evidencia del debuff **actualmente activo**, no simplemente que ocurrió un Normal Attack anteriormente.

Si se documenta una formación rival válida, Fire/Female/Vanguard pueden confirmarse o rechazarse por presencia y alcance. El prototipo exige Assaulter y Supporter; no simula acciones ni equipos. La presencia de protección/inmunidad puede impedir el CC, incluso con un aporte nominal confirmado; sigue siendo una limitación contextual separada.

## 7. Evolución y sensibilidad

| Experimento temporal, sin modificar catálogo | Resultado |
|---|---|
| Añadir globales +35/+40/+50 | 71,669 / 73,187 / 75,107; Very High los tres; cinco bandas anteriores cambian. |
| Añadir 40 globales +40 empatados | Mediana M pasa de 30 a 40; los nuevos empatan en High; 25 bandas anteriores cambian. Evolución grande de población, no umbral fijo. |
| Local HIGHEST +5000 | Score 82,139, High; al retirar M su rango mínimo es 0,382. La magnitud aislada no produce Exceptional. |
| Fire +5000 condicionado | Score 78,207, High contextual; rango mínimo 0,145. No acredita un mínimo confirmado sin Fire compatible. Cero bandas previas cambian. |
| Añadir +30 exacto / +30,001 casi idéntico | Ambos High. En ambos experimentos los mismos cinco +25 pasan de Moderate a Minor; no es efecto de romper el empate con 0,001. |
| Incrementar solo Chojuro 0,001 | Cambio máximo de Score 0,006811; cero cambios de banda, dentro de la cota derivada del normalizador. |
| 3 candidatos / 30 empatados / 30 casi iguales | Unbanded / Moderate / Moderate. |
| Multiplicador relativo de unidad no documentada | Unbanded; referencias de los 34 conocidos intactas. |

**Limitación explícita:** los cinco +25 están cerca del límite Minor/Moderate: rango suavizado 0,3560 antes y 0,3476 después de añadir un +30 idéntico; el Score baja solo 0,2248. Una banda discreta puede cambiar para un grupo empatado por una incorporación real, incluso con normalización continua. No recomiendo ocultarlo mediante excepciones, congelar referencias ni añadir histéresis dependiente del orden de inserción. Sí recomiendo mostrar el rango y la proximidad a frontera en diagnóstico/explicaciones. La aprobación debe asumir esta sensibilidad residual; el suavizado elimina saltos de Score/rango por romper empates, no garantiza bandas invariables.

Las magnitudes se saturan, los pools pequeños no obtienen bandas de élite por sí solos y los mecanismos no crean cohortes separadas. La amplitud canónica es una preferencia declarada por menor restricción lógica; no sustituye una comparación táctica frente a un rival concreto. Una futura ampliación del dominio de roles/géneros/naturalezas requiere versionar esta medida y sus pruebas. No se afirma que Exceptional de Boost sea imposible ni necesario: los actuales y estos sintéticos no satisfacen su estabilidad multicomponente.

## 8. Validación y reproducción

**18 pruebas Boost y 16 pruebas focales B v6 pasan.** Las focales se ejecutan como regresión de la política congelada; su antigua prueba de separación Boost queda histórica y no valida la política nueva. Las nuevas verifican referencia común, 24 pares de dominancia, compatibilidad RATE/DIRECT, reglas de formación, temporalidad, mínimos, testigos sin mezclas, referencia MAX/periodo, empates y sensibilidad.

Dos ejecuciones generan JSON idéntico byte por byte; SHA-256: `8c3c8a2d9bb687886aa54e868ea3eb705d883f86ae28b2ceb2c3fb1067eb7294`. La ablación dura está en `target/cc-boost-unified-v8-hard-final-20261009`. El registro de preservación/validación queda en `scratchpad/control-b/cc-boost-unified-validation.json`.

```powershell
python tools/test_mechanical_cc_boost_unified.py -v
python tools/test_mechanical_cc_focal.py -v
# Elegir un directorio nuevo: el analizador rechaza sobrescribir salidas.
python tools/analyse-mechanical-cc-boost-unified.py target/cc-boost-unified-review-new
# Ablación opcional, también en otro directorio nuevo:
python tools/analyse-mechanical-cc-boost-unified.py target/cc-boost-unified-hard-new --hard-score-rank
```

No se han ejecutado builds de aplicación para este cambio exclusivamente experimental. Se verifican hashes del diagnóstico, B v6 y archivos preservados, el diff ajeno y HEAD. No se modifican catálogo, perfiles personales ni bandas de producción; no hay commit.

## 9. Política recomendada y decisiones pendientes

Recomiendo **referencia Boost común de puntos confirmados, pesos 65/25/10, C desglosada y rango final suavizado**. Mantener Application B v6 como fue aprobado. No ajustar pesos para recuperar bandas antiguas.

Queda por aprobar: (1) subpesos de C y amplitud por cardinalidad canónica, (2) suavizado local del Score final de Boost con el prior existente del 1%, y (3) mínimos confirmados mediante un testigo compatible, con condicionales explícitos y banda general única. También debe aceptarse o revisarse la sensibilidad residual de los +25 próximos a frontera. No queda una duda de mecánica bloqueante sobre los nueve casos revisados; la implementación definitiva continúa sin autorizar.
