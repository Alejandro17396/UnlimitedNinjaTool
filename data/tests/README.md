# Calculation tests

Estos casos son especificaciones ejecutables del comportamiento acordado. El core Rust los ejecuta desde `crates/application/tests/fixtures.rs`, sin duplicar sus expectativas en código. También compara todos los totales y contribuciones del ledger con el informe de referencia Python.

```powershell
cargo test --workspace
cargo run -p application -- data/tests/static/senju_full_set.json
```

## Casos actuales

- `static/senju_full_set.json`: suma de piezas, cuatro pair bonuses, full-set y contribuciones que pueden superar cap.
- `static/yin_yang_full_set_genjutsu.json`: seis piezas, activación 2/4/6, buckets flat vs porcentaje y exclusión de efectos `ON_SKILL` del estado estático.
- `static/natsu_aw2_replacement.json`: AW2 reemplaza AW1 y respeta filtros por naturaleza.
- `static/nezuko_nature_targeting.json`: combinación de filtros de naturaleza y selectors de ranking marcados como no resueltos.
- `resolution/shodai_aw3_cancels_aw2.json`: AW3 elimina AW2 sin eliminar AW1.

## Ejecutar referencia

Desde la raíz del paquete:

```bash
python tools/reference_static_evaluator.py
```

El resultado se guarda en `data/tests/reference-test-report.json`.

El evaluator Python es una referencia temporal para comprobar semántica del schema. No condiciona el lenguaje ni la implementación final de la aplicación.
