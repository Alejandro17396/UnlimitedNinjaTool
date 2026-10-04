# Single-Stat Maximum — accepted and closed

Accepted after the user's manual testing and explicitly authorized for closure on 2026-10-04. No milestone number assigned. Closure commit: `feat(generator): add single-stat maximum` (resolve its hash with Git). Baseline HEAD `805a5e309e1d519acb1763b9abc50224acd8567d` (Generic Attack applicability `b3b8ed1` is already included).

## Scope and behavior

One stat and one explicit ContributionKind, within the current Generator domain. Equipment uses the selected compositions; Accessories uses **ActivePairs**, the selected contribution source (`SET_BONUSES` / `TOTAL_ACCESSORY`) and the selected relevance rule. The user explicitly confirmed that `EVERY_SET_CONTRIBUTES` respects the current criteria's stat, type and comparator direction, **without thresholds**. ALL/ANY and thresholds do not constrain Maximum.

Requirements retain their existing meaning. Nothing writes a threshold, replaces Generate results, ranks general combinations, runs on selector changes, or recommends that lower requirements are wrong. Calculation is requested with **Find maximum**, alongside each criterion's controls. The compact panel labels pool and scope, shows the exact result, one witness and its relevant contributions. Open maximum in Builder copies the loadout and uses the existing confirmation when replacing a different temporary draft.

Results and in-flight replies are invalidated by objective, pool identity and scope changes. Accessory relevance directions are part of identity only under Every set contributes. Changing a threshold leaves the informational result intact. Empty Equipment composition selection disables Find maximum rather than accidentally sending All compositions.

Explicitly outside this closure: **Ninja Maximum**, **Ninja Generator**, **multi-stat optimization**, **Owned/Wishlist/Custom Pool UI**, inventory and **Formation**, including weighted, Pareto and lexicographic optimization. No subsequent work is started by this closure.

## Architecture and algorithms

`engine::stat_maximum` shares objective resolution, exact projection, pools' normalized identity, presence tracking, work limits, canonical tie-breaking and disjoint coverage. `equipment_maximum` and `accessory_maximum` adapt the domain separately. Existing canonical selectors and evaluator remain authoritative; no new bonus/stage rules are introduced.

Equipment groups candidates by set/slot/stage and objective-presence, retaining the best interchangeable candidate with a canonical tie. Each set supplies a table over its assigned subset of six slots. The table uses `select_set_bonuses` for mandatory 2/4/6 bonuses at canonical stages, including negative and non-monotonic bonuses. Coverage processes each set once, joins disjoint subsets, and tracks set cardinalities for the selected compositions. It never builds Structural Combinations or Stage Profiles.

Accessories prepares same-set **active** pair choices with `select_pair_bonus`, then folds interchangeable pair choices by minimum stage, objective-presence and relevance. Each set supplies a table over four family subsets; a row owning all four families includes the mandatory canonical full bonus. Disjoint coverage fills all four families. Full bonus selection uses `select_full_bonus`; it does not assume higher stages improve the objective. EverySetContributes reuses the Generator's canonical ledger predicate, per element and per criterion, rather than testing the summed contribution of the whole set. For this rule only, an AccessorySolver is prepared to reuse criterion resolution and that predicate; **no rank/page search runs**. Its pair preparation is reserved against the work budget before construction.

Both adapters retain separate states for an absent objective contribution and a present contribution totaling zero. A negative compatible maximum remains negative rather than being replaced by an absent zero. The final witness is evaluated with the canonical Builder evaluator and reprojected exactly; a mismatch is an evaluation error, never a certified maximum. Generic Attack counts toward Physical/Strategy Attack only in the same kind; the actual ledger stat and kind are preserved in the contribution breakdown.

Tie order is lexicographic over candidate keys `(set_id, piece_id, canonical stage rank/position)` in canonical slot order. Progression is not a secondary optimization objective. Reordered definitions/candidates and duplicates produce the same witness and pool identity.

## Numerical contract

The shortest decimal representation of every projected domain `f64` primitive must fit an integer multiple of **10^-6**. It is parsed as decimal text, never obtained by multiplying and rounding a floating sum. The parsed amount and every addition are checked `i64` operations. Optimality compares integer units, without threshold epsilon, profile rounding or float accumulation order. Off-grid values, non-finite values and overflow return `UnsupportedObjective` without maximum/witness.

This defines exact decimal projection of the existing domain primitives; it cannot recover extra decimal digits already lost when JSON was parsed into the domain's `f64`. The canonical evaluator still exposes its existing float ledger/summary. That evaluator is unchanged; it does not decide Maximum's ordering. Relevance intentionally keeps its existing Generator predicate and numerical semantics.

JSON amounts use `{ "units": "120000000" }` and `scale: 1000000`, so JavaScript never rounds large integer units. The server supplies the exact display text. Flat and Percentage Points are separate queries, as are distinct stacking/cap kinds. Multiplicative/unknown non-additive objectives are unsupported.

## Final API

Engine entry points:

```rust
maximize_equipment(objective, &EquipmentPool, &EquipmentMaximumScope, definitions, stats)
maximize_accessories(objective, &AccessoryPool, &AccessoryMaximumScope, definitions, stats)
// Each also offers a _with_limits entry point.
```

Pools contain explicit `candidates: Vec<EquipmentSelection/AccessorySelection>`: `{set_id, piece_id, stage}`. Existing catalogue_pool produces All; callers can already pass partial pools without modifying either optimizer. Candidates are validated, sorted and deduplicated. Identity is a deterministic FNV-1a hash of normalized candidates, for UI invalidation rather than security. Application results also carry the catalogue revision and normalized candidate count.

Read-only application entry points `equipment_maximum` / `accessory_maximum` provide All. Their `*_from_pool` counterparts take a typed explicit pool and a display label. Tauri commands are `maximize_equipment_stat` and `maximize_accessory_stat`, operating on the shared immutable snapshot on a blocking thread, independently of search sessions/ranking.

```json
{
  "request": {
    "objective": {
      "stat_id": "stat:damage_rate",
      "kind_id": "ADD_PERCENT_POINTS|ADDITIVE"
    },
    "pool": "ALL",
    "scope": { "compositions": [[6], [4, 2], [2, 2, 2]] }
  }
}
```

Accessory scope instead carries `source`, `relevance`, and `relevance_criteria: [{stat_id, kind, comparator}]`; ActivePairs is the adapter's fixed domain. Empty engine Equipment compositions means All; the UI sends its concrete nonempty current selection.

The DTO returns `status`, `objective`, `resolved_kind`, exact `maximum`, `scale`, `maximum_text`, `witness {loadout, evaluation}`, `contributions` (display labels plus raw source/effect/stat/kind/exact amount), `pool`, `scope`, `scope_label`, `reason`, deterministic `work` and observational `elapsed_ms`.

Statuses are `EXACT`, `NO_VALID_LOADOUT`, `NO_COMPATIBLE_CONTRIBUTION`, `UNSUPPORTED_OBJECTIVE`, `WORK_LIMIT_EXCEEDED`. Only Exact carries a maximum and witness. Invalid candidate/scope or canonical-evaluation failure is a typed engine error/IPC error, rather than one of those domain outcomes. Work defaults: 2,000,000 preparation steps, 2,000,000 local states and 5,000,000 cover transitions. Exceeding a limit never exposes an incumbent as certified.

## Real catalogue and performance

Measured on the current 185-definition package (`2026.10.04-display-text`), 55 Equipment sets / **512 candidates**, 49 Accessory sets / **448 candidates**. Release measurement, sequential tests, same machine; timings are observational, never regression thresholds. Maximum timings include pool production, normalization, canonical witness evaluation and presentation, excluding catalogue loading/IPC. Generator timings include solver preparation and complete structural ranking, excluding page expansion/presentation. Costs are different operations; a selective Generator query can be cheaper than Maximum.

| Objective                           | Equipment All · Standard | Accessories All · ActivePairs · AnyValid |
| ----------------------------------- | -----------------------: | ---------------------------------------: |
| CC Resistance · Percentage Points   |            50% (10.1 ms) |                        141% (4.3–4.8 ms) |
| Damage Rate · Percentage Points     |           120% (10.7 ms) |                        160% (4.3–4.7 ms) |
| Speed · Flat                        |          86,500 (9.2 ms) |      No compatible contribution in Total |
| Attack · Percentage Points          |            70% (10.3 ms) |                        115% (4.0–4.7 ms) |
| Physical Attack · Percentage Points |            70% (10.3 ms) |                        115% (4.1–4.6 ms) |
| Physical Attack · Flat              |         86,500 (10.3 ms) |      No compatible contribution in Total |
| Agility · Flat                      |                        — |                  227,000 in Total (4 ms) |

Accessory percentage maxima above coincide for SetBonuses and TotalAccessory **on this catalogue**, not by design. Labels always name the actual source. EverySetContributes can change the maximum because relevance depends on current criteria.

| Normal Generator query, current production caps             | Ranking time | Structural combinations | Complete |
| ----------------------------------------------------------- | -----------: | ----------------------: | -------- |
| Equipment Standard · Damage Rate >= 100%                    |       8.5 ms |                     356 | Yes      |
| Equipment Standard · Attack >= 0%                           |     257.6 ms |                  20,529 | Yes      |
| Equipment Standard · Speed Flat >= 0                        |     388.9 ms |                  29,260 | Yes      |
| Equipment Standard · Physical Attack Flat >= 0              |   1,108.1 ms |                  29,260 | Yes      |
| Accessories ActivePairs · SetBonuses · CC Resistance >= 60% |   2,221.5 ms |               1,493,215 | Yes      |

Equipment Maximum uses 19,081 local visits (31,233 for Physical Attack Flat), 8,980–16,075 coverage transitions. Accessories uses 2,149 local visits and 4,157–5,454 transitions. Production regression tests assert exact known results and generous work bounds, never machine-specific latency. The expensive Generator comparison is an explicit ignored measurement test.

## Validation and remaining limitations

Engine tests compare against independent exhaustive canonical evaluation and **complete** existing rankings in small pools. Fixtures cover 2/4/6, pair/full bonuses, mixed/non-monotonic stages, mandatory negative bonuses, partial pools, arbitrary selected compositions, Generic Attack, Flat/Percentage Points, absent/zero/negative contributions, canonical deterministic ties, unsupported precision/overflow, invalid requests and limits. Seeded small-pool tests broaden the corpus. An UNSPECIFIED-stage fixture also distinguishes a full Builder-only loadout from ActivePairs.

Application tests check exact JSON units, canonical witness DTO equivalence, explicit pool metadata/scope, no writes and real production maxima/work bounds. Frontend tests check manual execution, all non-exact states, transport retry, Builder copy/confirmation, in-flight invalidation, and actual Generator scope/invalidation with thresholds omitted. All **355 frontend tests pass** with two workers; the first unrestricted run hit two existing 5-second timeouts under concurrent Rust compilation, then passed without test changes when concurrency was bounded.

Validation commands:

```text
cargo test --workspace --offline
cargo clippy --workspace --all-targets --offline -- -D warnings
cargo fmt --all -- --check
cargo test --release -p application --test stat_maximum --offline -- --nocapture --include-ignored --test-threads=1
npx tsc -p frontend/tsconfig.json --noEmit
npx vitest run --config frontend/vite.config.ts --configLoader runner --maxWorkers 2
npx vite build --config frontend/vite.config.ts --configLoader runner
node --test --test-name-pattern "Single-Stat Maximum" tools/desktop-smoke.mjs
```

All validation above passed: workspace Rust suite, the final 13-case Maximum integration suite plus exact-number unit tests, Clippy with warnings denied, Rust/Prettier formatting, TypeScript, 355 frontend tests, frontend production build, release measurements and the real desktop smoke. The final numeric fixtures also prove that a single 10^-6 tick beats a canonical tie, cap kinds never mix, and absent zero loadouts cannot dominate a negative compatible maximum.

The runner config loader avoids the sandboxed esbuild directory traversal failure of the default loader. The desktop smoke passed using an isolated debug profile and checks real IPC, labelled scope, witness-to-Builder opening, unchanged thresholds, relevance invalidation and byte-identical catalogue. WebView2 CDP requires execution outside the sandbox (sandbox attempts disconnected); the successful test only uses `target/desktop-smoke-*` profiles. Build its embedded frontend with `cargo build -p unlimited-ninja-desktop --features custom-protocol --offline` after the frontend build. Both screenshots were visually inspected; this test uses the 11-definition reference seed, while numerical production regression uses the full 185-definition package.

Limitations: static standalone contributions only; no Ninja baseline, combat conditions or game simulation. No inventory/pool picker UI, tie counts or tie enumeration, persistent maxima, or Builder-wide Accessory maximum. Results can be unsupported under the declared precision contract or incomplete under work limits. UI state is temporary; leaving/re-entering a Generator discards its Maximum panel. Existing Generate ranking costs/caps are unchanged. Real profile and normal release executable are not updated by this work.

The implementation remains useful before Ninja Generator: it provides reusable objective/pool/precision/result infrastructure and exact scalar domain adapters without deciding Ninja search architecture. No dependency requiring postponement was found.

## Final closure review

All 30 changed/new files were reviewed and belong exclusively to Single-Stat Maximum, its integration, documentation or tests. Existing Generator changes expose canonical relevance and pool identity; they do not alter Generate's search or requirement semantics. The closure changed only documentation, so the previously successful validation and the user's manual acceptance remain applicable; no additional full test run was needed. Final formatting and diff checks were performed before committing.

The final behavior preserves current pool and scope, including selected Equipment compositions and Accessory ActivePairs/source/relevance without thresholds. Only `Exact` presents a certified maximum. Stat/kind/pool/scope changes invalidate prior and in-flight results. Witnesses open in the corresponding Builder. Find maximum neither changes thresholds nor replaces Generate results.

## File inventory

New engine files: `stat_maximum.rs`, `equipment_maximum.rs`, `accessory_maximum.rs`, integration suite `tests/stat_maximum.rs`. Engine module exports and typed pool wrappers added; only canonical relevance visibility changes in the existing Generator.

New application service and tests: `crates/application/src/stat_maximum.rs`, `crates/application/tests/stat_maximum.rs`; module export and pool identity in both Generator options. New Tauri command module/export/registration; shared snapshot method visibility.

Frontend: new `StatMaximum.tsx` and its tests; Equipment/Accessory Generator integration and integration tests; optional CriteriaEditor action, API types/commands, English text and compact CSS. One isolated desktop smoke test. This report plus the two handoff entry points.

Closure change inventory relative to the baseline (20 modified, 10 added):

```text
M  START-HERE-NEXT-SESSION.md
M  crates/application/src/accessory_generator.rs
M  crates/application/src/equipment_generator.rs
M  crates/application/src/lib.rs
M  crates/engine/src/accessory_generator.rs
M  crates/engine/src/accessory_pool.rs
M  crates/engine/src/equipment_pool.rs
M  crates/engine/src/lib.rs
M  docs/CURRENT-STATE.md
M  frontend/src/AccessoryGenerator.test.tsx
M  frontend/src/AccessoryGenerator.tsx
M  frontend/src/EquipmentGenerator.test.tsx
M  frontend/src/EquipmentGenerator.tsx
M  frontend/src/SemanticFilters.tsx
M  frontend/src/api.ts
M  frontend/src/i18n/en.ts
M  frontend/src/style.css
M  src-tauri/src/generators.rs
M  src-tauri/src/lib.rs
M  tools/desktop-smoke.mjs
A  crates/application/src/stat_maximum.rs
A  crates/application/tests/stat_maximum.rs
A  crates/engine/src/accessory_maximum.rs
A  crates/engine/src/equipment_maximum.rs
A  crates/engine/src/stat_maximum.rs
A  crates/engine/tests/stat_maximum.rs
A  docs/single-stat-maximum.md
A  frontend/src/StatMaximum.test.tsx
A  frontend/src/StatMaximum.tsx
A  src-tauri/src/stat_maximum.rs
```
