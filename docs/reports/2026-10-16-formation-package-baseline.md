# Formation Package: Nature baseline y Control Offense separado

## Contrato final

La matriz principal compara la rama Nature determinada, no el total de cualquier receptor
con esa Nature. Para la misma consulta N y clave k, suma fuentes estáticas compatibles una
vez por occurrence/acción, sin rellenar traits adicionales. Delta = B − A sobre esa rama.
Una contribución Fire AND Support, Self, exclude-self o dependiente de un oponente queda
como término cualificado; no es cero, no se pierde y no impide el delta de la base.
Las filas Nature y los miembros reales no se suman entre sí.

Regresiones exactas: Earth Speed 468/468 da 0 pp, con residuals iguales o diferentes;
Earth HP 165/155 da −10 pp. El cambio de ramas mantiene Modified para Only differences,
aunque el delta de la base sea cero. No se implementa cancelación algebraica de residuals.

El inspector mantiene una consulta lógica idéntica A/B, coherente con la identidad del
catálogo. Fire + Support incorpora la rama Fire AND Support; las dimensiones aún sin fijar
pueden impedir un total estático completo. Applied conserva los miembros reales y el ledger
canónico. Por ejemplo, Self +93 no entra en Earth baseline 468, pero el miembro real recibe
561. Members sigue seleccionando Applied.

## Disponibilidad

El motor contextual emite `scope: NATURE_BASELINE | LOGICAL_PROFILE` y
`blocks_nature_baseline` en cada residual. React consume esa decisión y los deltas del
motor común; no reconstruye sumas ni infiere equivalencias.

- QUALIFIED conocido no bloquea Nature baseline.
- Una rama con traits conocidos sin fijar sigue fuera de la base, aunque la acción de esa
  rama no esté evaluada. Se conserva su estado UNKNOWN y su advertencia.
- UNKNOWN numérico sobre la rama determinada impide certificar la clave compatible.
  Sin contribución conocida, la celda es Unknown/value null, nunca una ausencia cero.
  Con partes conocidas se conserva su valor parcial, marcado Unknown, sin delta.
- Fuentes no evaluables y perfiles inválidos conservan Unknown/Unavailable. Consultas A/B
  distintas no producen un delta certificado.
- UNKNOWN sin clave conserva la guardia amplia del total de perfil lógico. Una acción
  explícitamente no numérica no contamina todas las bases de la matriz Nature: aparece
  como efecto adicional sin evaluación numérica. Se conservan el original y su provenance.
- Dinámica/ranked/quantity/chance/timing no entra en la rama estática. La activación y los
  datos originales se conservan incluso si hay además metadata no soportada.

La UI muestra Nature baseline y qualified additions, sin calificar toda base como subtotal
inacabado. Un verdadero UNKNOWN tiene su explicación y Baseline delta unavailable.
Sources & breakdown sigue siendo humano; Technical details permanece cerrado.

## Control Offense

Es una agrupación de componentes, no una sexta base. El adaptador produce hechos raw y
utiliza el diff común: Control Rate recibido conserva el contrato de Package; las políticas
de reducción de CC Resistance enemiga conservan stat, operación original, provider, selector,
cap y provenance. Sus valores con signo se comparan como cambios en la misma stat enemiga.
ADD_PERCENT_POINTS(-35) y REDUCE_PERCENT_POINTS(35) dan −35 para este componente raw.
No se suma Control Rate con reducción de resistencia.

Un selector enemigo distinto es otra clave. No se afirma que el enemigo exista ni se
transfiere su reducción a una stat aliada. Magnitudes dinámicas/ranked y acciones no
soportadas quedan en los términos cualificados del grupo. UNKNOWN de una política estática
compatible impide su delta, incluso si también hay una parte conocida. Un UNKNOWN de una
acción demostrablemente dinámica no invalida otra política estática.

La UI pagina los componentes y muestra cobertura, fuentes y explicación. El componente
Control Rate aparece en el grupo una vez, sin duplicar su fila en la tabla principal.
Las cinco bases nominales existentes y Nominal pp tienen ayuda; Control Defense se describe
como dimensión comparativa de anti-control, no necesariamente como una stat del juego.

## Evidencia encontrada sobre CC

No se encontró certificación de una fórmula general de éxito, cap/floor o un eje universal
Control Offense. Sí existe una equivalencia nominal contextual aprobada en Discovery:

- `docs/48-mechanical-cc-components.md`, política Application B v6 / Boost B v8.
- `crates/application/src/mechanical_cc.rs`: `nominal_points = base_points + own_points`
  para intentos RATE_BASED. `points` suma magnitudes favorables deduplicadas, Applicable y
  opening, con operaciones pp/metadata soportadas y status compatible. Boost toma el máximo
  de puntos entre intentos RATE compatibles; no los suma entre aplicaciones CC.
- `mechanical_cc_policy.rs`: magnitud/coverage/disponibilidad son una política comparativa
  versionada, con prueba de existencia/solape de objetivos separada. Enemigos con Nature,
  gender o eventos no demostrados siguen Conditional/Potential; DIRECT no recibe tasa ficticia.
- `mechanical_cc.rs::can_favour_rate` y `strategic/control.rs` conservan selectores,
  Nature del receptor real, identidad CC, own/support y compatibilidad.
- `mechanical_cc` prueba own auras solo RATE, exclusión Self-only/DIRECT, reducciones
  ranked como potenciales y Nature enemiga independiente de Nature del receptor.
- `cc_policy_parity::contextual_proofs_keep_target_existence_coverage_and_event_time_separate`
  y las fixtures oracle certifican esa política, no una probabilidad final de combate.
- `strategic::impact::nominal_components` mantiene solo la equivalencia defensiva CC;
  `CcSuccessFormulaUnresolved` sigue presente. Las pruebas Impact y Formation excluyen
  una composición ofensiva automática.

Esta evidencia no se convierte en CONTROL_OFFENSE compuesto. Para proponerlo haría falta
la decisión del usuario sobre un contrato acotado a RATE/identidad/objetivos/timing y pruebas
de solape, deduplicación, signs, caps/floors y exclusión DIRECT, o una fórmula general nueva
certificada. Esta entrega solo agrupa los mecanismos separados autorizados.

## Alcance y working tree

No cambia el motor común, Applied, la evaluación de receptores, las bases, Nature, gear ni
la persistencia. No hay Full Formation, score, ganador, simulación o resolución nueva de
ranked/azar. Se conserva el working tree previo; no se crea commit ni se toca el index.
La decisión vigente queda incorporada como §20 de docs/50; el informe UX anterior se
conserva como registro histórico con enlace a esta actualización.


## Validación ejecutada

- Rust: **196 pasados, 0 fallos, 2 ignorados existentes**, en 14 binarios de tests.
  Incluye Formation Comparison engine (31), application (11), Comparison y profiles,
  Formation, strategic Impact/catalogue/signals, Mechanical CC (13) y policy parity (7).
  No se presenta como una nueva ejecución de todos los generadores ajenos a este cambio.
- Frontend completo: **712 tests pasados, 51 archivos, 0 fallos**. Incluye baseline/delta,
  qualified additions, UNKNOWN numérico/no numérico, grupo CC separado, cobertura,
  ayudas de las cinco bases y las regresiones UX previas.
- `cargo clippy --workspace --all-targets -j 2 -- -D warnings`: correcto.
- `cargo fmt --all --check`, Prettier, typecheck y build frontend: correctos.
- `npm run tauri -- build --debug --no-bundle`: correcto, ejecutable en target/debug.
- Smoke Tauri/WebView2 + IPC + SQLite: **6 pasados, 0 fallos**. Comprueba la baseline en UI,
  captura inmutable, Applied/Members, loadouts, búsqueda/hover, Builder y persistencia read-only.
  El snapshot de Nezuko añade Control Rate +25 para Water y no lo confunde con Control Defense
  de Fire; no existe basis ofensiva compuesta. El inicio CDP usa el permiso necesario para
  WebView2 y perfiles aislados bajo target, sin usar bases personales.

Comandos de la pasada final:

```powershell
$env:TEMP = Join-Path (Get-Location) 'target\rust-test-temp'
$env:TMP = $env:TEMP
cargo test -p engine -p application --test formation_comparison --test formation --test comparison --test comparison_profiles --test strategic_impact --test strategic_report --test strategic_signals --test strategic_impact_catalogue --test mechanical_cc --test cc_policy_parity -j 2 -- --test-threads=2
cargo clippy --workspace --all-targets -j 2 -- -D warnings
cargo fmt --all --check
$env:TEMP = Join-Path (Get-Location) 'target\frontend-test-temp'
$env:TMP = $env:TEMP
npm test -- --maxWorkers=2
npm run format:check
$env:CARGO_BUILD_JOBS = '2'
npm run tauri -- build --debug --no-bundle
node --test --test-name-pattern 'comparison|Formation Builder' tools/desktop-smoke.mjs
```

La suite completa frontend se repitió tras corregir las fixtures nuevas y una expectativa
de mayúsculas de cobertura. Los resultados indicados corresponden a la pasada final completa.
Persisten los avisos de hard links del cache del sandbox (copia de archivos) y del tamaño
conocido del bundle Vite; no impiden los checks ni son nuevos warnings de código Clippy.

Evidencia local: target/package-baseline-validation.json; logs package-baseline-*-final / validated;
smoke y capturas target/desktop-smoke-r8wCpE. Se inspeccionó visualmente la captura Package.
El diagnóstico real Natsu + Shodai mantiene Fire Speed 234/234 → 0, HP 70/70 → 0 y
Damage/Avoid Defense 90/90 → 0, con Self de Natsu (+93/+60/+75 respectivamente) como ramas
cualificadas de A, no bloqueantes. No se atribuye este roster a los ejemplos del vídeo.

HEAD sigue en 4bd3799; index vacío, sin commit. El estado completo del working tree previo
se conserva, con esta pasada añadida; los artefactos de validación quedan bajo target.
