# Generic Attack applicability

Corrección posterior e independiente del Intake (no lo reabre ni toca sus datos, su paquete ni `stat:attack` como identidad). Commit: `fix(filters): apply generic Attack to physical and strategy requirements` (resolver su hash con Git).

## Problema

`Attack`, `Physical Attack` y `Strategy Attack` son tres stats distintas. `Attack` es genérico y beneficia a ambos canales, pero filtros y generadores comparaban `stat_id` exacto: `Attack +20%` no servía para un requisito `Physical Attack >= 20%` ni `Strategy Attack >= 20%`.

## Semántica aprobada

Solo para **evaluar requisitos**, siempre respetando `ContributionKind`:

| Contribución | Cuenta para un requisito de |
|---|---|
| `Attack` | `Attack`, `Physical Attack`, `Strategy Attack` |
| `Physical Attack` | solo `Physical Attack` |
| `Strategy Attack` | solo `Strategy Attack` |

Un requisito `Attack` cuenta únicamente `stat:attack`. `Attack +20%` con `Physical Attack +15%` da 35% para Physical y 20% para Strategy; un mismo `Attack` puede satisfacer a la vez un requisito Physical y uno Strategy. La relación es **de solo lectura**: no transforma `Attack` en dos efectos, no consume ni duplica nada en el ledger y no cambia el Static Summary, los structured effects, el catálogo ni el display. Defense queda fuera (ya se representa con Physical + Strategy Defense).

## Implementación

- **Regla única** en `domain` (`mechanics.rs`): tabla declarativa `REQUIREMENT_APPLICABILITY`, con `contribution_applies_to_requirement(contribution, required)` y `requirement_stats_served_by(contribution)`.
- **Un solo predicado** de motor, `counts_toward` (`engine/semantic_filter.rs`), usado por todas las rutas que comparaban `stat_id`: semantic filter (`evaluate_stage`), Ninja Filter, `tally` y `outcomes` del Equipment Generator, `outcomes` y relevancia del Accessory Generator, y los dos oráculos de referencia. La DP de los generadores no necesitó cambios: sus bounds y máscaras salen de `tally`.
- **Tipos de contribución.** `requirement_kinds` hace que Physical y Strategy Attack ofrezcan también los tipos que aporta `Attack`; `resolve_kind` los usa y `stat_rows` los muestra. Un criterio sin `kind` sobre una stat con un único tipo propio se resuelve como antes (p. ej. Physical Attack plano de las piezas); para que `Attack +X%` cuente, el requisito debe evaluarse en el tipo porcentual (la UI muestra el selector «Contribution type» cuando la stat tiene más de un tipo, p. ej. Physical Attack: Flat / Percentage points). Magnitudes incompatibles (plano frente a porcentual) nunca se suman.

## Verificación

- Tests nuevos en `crates/engine/tests/attack_applicability.rs` (regla, filtro, Equipment Generator contra el evaluador canónico y los dos solvers, Accessory Generator contra el solver de referencia, ausencia de doble conteo, tipos que no se mezclan) y uno en `crates/engine/tests/ninja_filter.rs`. Dos aserciones de `crates/application/tests/semantic_filter.rs` que fijaban la semántica anterior («Physical Attack no se ofrece / sin matches», cuando solo era stat de piezas) se actualizaron conservando su intención.
- `cargo fmt --check`, Clippy `-D warnings` y `cargo test --workspace --no-fail-fast -j 1` (562 pruebas, 0 fallos); frontend 312 pruebas (TypeScript sin cambios).
- Comprobación manual con el ejecutable debug sobre un perfil de prueba vacío (nunca el real): en Equipment Generator, Physical Attack y Strategy Attack muestran el selector Flat / Percentage points; `Physical Attack [Percentage points] >= 50` encuentra combinaciones gracias a `Attack +50%` (con 51 no hay ninguna, y `Attack >= 50` coincide); Strategy muestra +55% (Attack más bonus propio de Strategy); en Accessory Generator `Physical/Strategy Attack >= 20%` encuentra combinaciones con `Attack +50%`.
