# 43 — Guided Discovery UI (Strategic Profiles)

2026-10-09: [Control declarative discovery (Hito B)](47-control-guided-discovery.md) extends the same
Ninja screen with dealers/supports, topology, compatibility and opening evidence. The optional
Control request uses explicit components, not v1 numeric bands; other profile/gear results stay unchanged.

2026-10-07 supplement: [B1/B2 evidence integration](45-strategic-impact-evidence.md) adds unbanded
Ninja Mechanical Impact on demand inside Why?, plus an output-only Ninja Role filter. Search,
current All semantics, Contribution, bands, thresholds and kind counts below remain legacy.
There is no main Self/Allies/Any query selector or Team search. This intermediate delivery is functionally accepted; Phase B is not complete.

Date: 2026-10-06. Status: **closed for this milestone and committed** (user decision; a more detailed
manual test by the user follows later, corrections would be separate work). Decision
record: [ADR-045](adr/ADR-045-guided-discovery-ui.md). Based on HEAD `a15bf54` (Strategic Signals
Engine closure, tree clean). Engine: [docs/42](42-strategic-signals-engine.md) /
[ADR-044](adr/ADR-044-strategic-signals-engine.md), unchanged by this milestone.

Guided Discovery is the first usable UI over the Strategic Signals Engine, aimed at players who do
not yet know every stat and mechanic: "I want Tanking", "Damage + Anti-Control", "only High or
better", "why is this Ninja here?", "what does it give itself vs the team?".

## 1. Principles

* **The engine decides, the UI presents.** No band, threshold, percentile, AND match, ordering,
  shape, hybrid, counter coverage or carrier total is computed in TypeScript. Defaults (minimum
  band, tier, stage, hybrid band) come from Rust (`get_strategic_discovery_options`).
* **Not Collections.** Profiles are dynamic queries over the catalogue; nothing is stored, no
  Collection is created or changed, no new persistence.
* **Not Advanced Filters.** A simple discovery layer; precise filtering stays in the Library's
  Advanced filters, linked from Guided Discovery (and back).
* **No false exhaustiveness.** Not-evaluated text, unverified channels, conditional signals and
  rare capabilities are always visible as such.

## 2. Architecture

```
engine::strategic (docs/42, unchanged)
application::strategic_discovery   (crates/application/src/strategic_discovery.rs)  NEW
  DiscoveryIndex      StrategicIndex at MAX (populations) + every entity's BASE signals +
                      lazily cached signals of other stages; built once per catalogue identity
  discover()          query -> engine `match_profile` + `rank_matches` -> cards (projection)
  explain()           EntityProfile -> Explanation (projection with labels and recipients in words)
  CurrentStages       Current awakening from Saved Ninja Builds
  options()           engine defaults for the controls
src-tauri/src/strategic.rs  NEW   StrategicState cache + 3 commands
frontend/src/strategicApi.ts      NEW   contract types + invoke wrappers
frontend/src/GuidedDiscovery.tsx  NEW   view (controls, cards, Why?)
frontend/src/i18n/discovery.ts    NEW   `dsc*` texts (+ `GuidedDiscovery`)
frontend/src/App.tsx              nav entry, session, Library link, catalogue-change reset
```

`strategic_discovery` reuses `application::strategic_profiles::strategic_index` (active catalogue
only: archived content is never discovered) and the existing presenters
`presentation::{target, stat_label, immunity_label, label}` (recipients as "All allies including
self; Natures: Fire, Water, Earth", "1 lowest ranked allies…").

## 3. Tauri commands

| Command | Input | Output |
|---|---|---|
| `get_strategic_discovery_options` | — | `DiscoveryOptions` (profiles, `min_bands` = [engine default MODERATE, HIGH], defaults for tier/stage, hybrid band, lenses, stages, kinds) |
| `discover_strategic_profiles` | `DiscoveryRequest {profiles, min_band, tier, lens, stage, kind}` | `DiscoveryResponse {catalogue, kind, stage, min_band, counts, evaluated, results: DiscoveryCard[], current?}` |
| `explain_strategic_profile` | `ExplainRequest {id, stage, tier, lens}` | `Explanation` |

All are read-only, run on a blocking thread over the shared active snapshot, and never hold the
catalogue lock while computing. An empty profile list is refused (`INVALID_DATA`), never answered
with "everything". Only `discover` with `stage = CURRENT` reads user data (Saved Ninja Builds);
nothing writes.

## 4. Cache and invalidation

`StrategicState` holds one `Arc<DiscoveryIndex>` keyed by `CatalogueSnapshot::identity()`
(`pack@version+rN`). Every command takes the shared active snapshot (`SharedSnapshot::get_active`)
and reuses the index when the identity is the same; otherwise it builds a new one and drops the
old. The Game Data Manager's writes (Apply/Archive/Delete/Restore) go through
`SharedSnapshot::write`, which drops the snapshot when the revision moves; the next read carries
the new revision, so the index is rebuilt exactly once per catalogue revision. Changing a chip,
the minimum band, lens, tier, stage or kind never rebuilds it. The frontend drops its cached
answer and open "Why?" in `App.onCatalogueChanged`.

Measured on the real package (81 Ninjas / 55 Equipment / 49 Accessories): index build 0.22 s
release / 1.1 s debug (once per revision); a query (evaluates all 185 entities to fill the kind
counts) 23 ms release / 110 ms debug; an explanation ≈ 1 ms. No speculative optimization was
added. Ignored probe: `cargo test -p application --test strategic_discovery --release -- --ignored
--nocapture`.

## 5. Stage: `Base | Current | Max` (awakening / refinement stage)

Each entity is evaluated at the chosen stage **against the discovery populations at MAX**
(docs/42 §13, the same rule as `strategic_profile_at`): "this unit at this stage, compared with the
catalogue".

* **Max** (default): the highest awakening of a Ninja, the highest recorded stage of a set.
* **Base**: the first stage of each entity (BASE; for sets their first recorded stage).
* **Current** (user decision 2026-10-06): the awakening stored in the user's **Saved Ninja Builds**
  (`ProfileNinja.awakening_stage`), the only persistent `ProfileNinja` data that exists — there is
  no owned-roster. Rules: all saved builds of a Ninja agree → that stage (`SAVED_BUILD`); builds at
  different awakenings → **ambiguous, not evaluated, listed**; no saved build → **not evaluated,
  listed**; a saved stage the catalogue no longer has → listed as unavailable. Nothing falls back
  to Max silently. Equipment and Accessories have no stored current stage: Current reports
  `kind_supported = false` and the UI says "choose Base or Max"; their tabs show no count.

## 6. Contribution tier (distinct from the stage)

Engine enums kept; UI names chosen so that neither control is just "Base":

| Engine `Tier` | UI label | Meaning |
|---|---|---|
| `GUARANTEED` | Guaranteed | static effects to unrestricted recipients only |
| `BASE` (default) | **Formation-aware** | also formation-qualified effects (nature/role/gender/group), each labelled |
| `POTENTIAL` | Potential | also conditional and event effects at nominal value, with chance/trigger/duration; never summed into static values |

Default = engine default (`Tier::default()` = BASE → "Formation-aware"): sensible for discovery
because formation-dependent auras are the norm in this game, and every such contribution carries a
"Formation" tag.

## 7. Lens ("Point of view")

`All` (no lens, engine default) · `Carrier` (what it effectively gives itself; for gear, the wearer)
· `Enabler` (what it contributes to allies) · `Suppressor` (what it reduces or applies to enemies).
The lens filters what the engine reads (`ProfileRequest.lens`). With Carrier the "What it gives
itself" block (effective carrier totals, docs/42 §7.1) opens by default; it is the engine's
`CarrierSummary` as is: e.g. Hashirama-Madara **Physical Defense +115 = +80 Self + 35 all
allies**, Avoid Injury **+70, or +110 with a Fire/Water/Earth build**. Totals carry no band; each
part keeps its own band.

## 8. Profiles and query

Chips Tanking / Damage / Control / Anti-Control, multi-select, **AND** (engine `match_profile`),
minimum **Moderate** (engine `DEFAULT_QUERY_MIN_BAND`) or **High**. Tempo is never a chip (only a
secondary block inside Why?). Hybrid is never a chip: a card shows the engine's derived hybrid
label ("Tanking / Damage hybrid") when two or more profiles reach `hybrid_min_band` (High), with a
tooltip saying it is not a filter. Control's chip tooltip and help line say: *"Measures support for
landing crowd control, such as increasing Control Rate or reducing enemy Control Resistance. Direct
CC application from skills is not fully scored yet."* Results are in the engine order (bottleneck,
band sum, peak, name) — a test compares it with `strategic_query` item by item.

Kind is a single choice (Ninjas / Equipment / Accessories) with the match count of the same query
per kind: populations of different kinds (and Equipment 2/4/6 vs Accessory pair/full benchmarks)
are never shown side by side as if comparable.

## 9. Cards (scannable)

Name, portrait, role · combat type (Ninjas), stage used (+ "from saved builds"), each **selected**
profile's band with its shape and peak axis ("Tanking · Very High — Specialist · Defense"), the
hybrid label, tags *Formation* / *Conditional* when the peak contribution of a selected profile
depends on them, up to 3 badges of **rare capabilities** and **counters** of the selected profiles
(never mixed with bands), other profiles in one line, and "N text lines not evaluated". No stat
dumps; zero-band entities are never results (the engine needs ≥ Minor and the UI offers Moderate /
High).

## 10. Why?

Right-hand panel (Close; Open in Library). Selected profiles first and open, then other profiles
with something to say. Per profile:

* band, shape (+ axes), breadth lift; Control help;
* **What builds the level**: axes with band > None, each contribution with value, signal,
  recipients in words, band, availability tag (Formation / Conditional / Event + trigger, chance,
  duration), unit (Talent, Awakening AW1, "6-piece set · 4-piece bonus @R2", "Force pair @R1",
  "8-piece bonus @BASE"), source text, parts that add up, weaker alternatives (not added), and
  **How it compares** (population in words, n of universe, median, raw and adjusted rank, ratio to
  median, band by rank / by size, outlier, template);
* axes at or below a template value, collapsed ("only the excess counts");
* **Damage channels** (Tanking/Damage): Direct / DoT / Penetration with band, acting axes and
  **Unverified** axes (never counted);
* **Rare capabilities** and **Counters** as separate blocks; counter coverage only when the engine
  computes it ("Neutralizes 8 of 9 sources · …"), otherwise "Coverage not computed: the arithmetic
  is not confirmed"; categorical immunities listed;
* capabilities listed but not scored, costs, recorded-but-unscored atoms.

Then **What it gives itself** (carrier totals, open with the Carrier lens), **Tempo (secondary)**,
**Not evaluated (N)** with reason and location, and the number of signals outside the chosen tier
and lens.

## 11. Location

A **Guided Discovery** item at the top of the sidebar's *Library* group (user-approved). Each
result has *Open in Library* (selects the entry in its Library list); the header links to the
Library's **Advanced filters** for the current kind; each Library list has a small "Not sure which
stats you need? Try Guided Discovery" link. No other navigation change. State (choices, results,
page, open Why?) survives navigation and is dropped only by a catalogue write.

## 12. UX states

No profile (prompt with examples) · loading · results · **zero results** (message + hint, never
"0" cards) · Current: unsupported kind, nobody resolved, missing / ambiguous / unavailable lists ·
entity no longer in results (Why? keeps its stage with a notice) · backend errors with Retry (query,
explanation, options).

## 13. Tests

* `crates/application/tests/strategic_discovery.rs` (13 + 1 ignored timing probe, real package):
  engine defaults; same results and order as `strategic_query` for several queries and both bands;
  AND (intersection), High ⊂ Moderate, no zero band, empty query refused; kinds never mixed and
  counted; hybrid = engine label only; Base vs Max (Human Path Pain's Ignore Defense only at AW1,
  unknown stage refused); Current from saved builds (agreeing, ambiguous, unavailable, missing,
  never Max, sets unsupported and uncounted); tiers (Orochimaru (Akatsuki)'s lowest-HP +50 only in
  Potential, conditional, selector in words; Hashirama's AIR carrier 110 vs 70 Guaranteed); lenses
  (Jigen's group buff Enabler only; Suppressor reads enemies only); Hashirama Why? (DEF +115 =
  80 + 35, SELF 80 normalized, not-evaluated lost-HP line); counters/rare apart (Armored Jiraiya
  Reflect 170 counter without coverage, Fuu and Hayate&Yugao shield resistance 25 with coverage,
  Kurotsuchi RID coverage, Sarada two RID 40 never 80, Chojuro shield rare + unverified channels +
  Control FORMATION, card badges); gear units and benchmarks; archived exclusion.
* `src-tauri/src/strategic.rs` (2): cache reused across interactions, rebuilt after a real catalogue
  write moves the revision (removed Ninja disappears); command boundary JSON and empty-query error.
* `frontend/src/GuidedDiscovery.test.tsx` (12): no profile; chip select/deselect and AND request;
  Control help; Moderate/High, Base/Current/Max, tiers (Formation-aware ≠ Base), lens, kind; cards;
  empty state; Current notices; Why? open/close with rare/counters/coverage/channels/carrier/
  not-evaluated/tempo and Open in Library; lens re-explains; error + Retry; Advanced filters link;
  App integration (Library group entry, Library link, Advanced filters reachable, state kept,
  Collections reachable).
* `tools/desktop-smoke.mjs`: new real-IPC smoke (isolated seed profile): options, AND over IPC,
  Current without saved builds, Why? open/close, catalogue and user data byte-identical.

## 14. Limitations (known, not resolved here)

* Current only knows Ninjas with Saved Ninja Builds; no owned roster exists. Sets have no Current.
* Base/Current profiles are compared with MAX populations by design (docs/42 §13).
* Labels of axes, stats and recipients come from Rust in English (the app's i18n is English-only);
  game vocabulary is kept.
* No weights between axes, no CC application scoring, no scenario evaluation (engine limits,
  docs/42 §18). Coverage only for RID and shield resistance.
* Kind counts require evaluating every entity per query (≈110 ms in debug); acceptable now.

## 15. Deviations

None from the engine contract (no engine file changed). Presentation choices: the kind is a single
choice (not "All kinds") to avoid comparing incompatible benchmarks; the lens control adds "All"
(the engine's no-lens default); the min-band choices are Moderate/High as requested (the engine
accepts any band ≥ Minor; the smoke uses Minor over IPC only).

## 16. Manual smoke plan

Launch `target\debug\unlimited-ninja-desktop.exe` (it opens your normal profile; Guided Discovery
writes nothing). Sidebar → LIBRARY → **Guided Discovery**.

1. No chip selected: the prompt appears, no results.
2. Select **Tanking**: Ninja results; tabs show counts for Equipment and Accessories.
3. Add **Damage**: headline "… reach Tanking and Damage (Moderate or better)"; every card shows both
   bands (AND). Remove Tanking: only Damage.
4. With Tanking + Damage, switch **Moderate → High**: fewer results (17 of 81 at revision 9), all
   High+.
5. Find **Hashirama-Madara** and **Orochimaru (Akatsuki)**; check the hybrid tag and shapes
   (Hashirama Specialist · Defense; Orochimaru Generalist).
6. Press **Why?** on Hashirama: Tanking — Defense +80 Self (Very High) and +35 all allies, the
   P/S shield 60 under Rare capabilities, "Every 10% self hp loss…" under Not evaluated.
7. Switch Point of view to **Carrier**: "What it gives itself" opens: Physical Defense +115 (+80
   Self, +35 all allies); Avoid Injury +70, or +110 with a Fire/Water/Earth build.
8. Contribution **Potential**, Why? on Orochimaru (Akatsuki): +50 Avoid Injury to the lowest-HP
   ally appears as Conditional (single target). Back to **Formation-aware**: it disappears.
9. Select only **Damage**, Point of view All, find **7-tail Fuu** → Why? → Counters: Resistance to
   Defense Shield +25 with "Neutralizes 0 of 2 sources…"; Attack Reduction Resistance without
   coverage. Also check **Armored Jiraiya** (Reflect resistance is a Tanking counter, not an axis),
   **Kurotsuchi** (RID coverage), **Uchiha Sarada** (two RID 40), **6th Mizukage Chojuro** (shield
   rare capability, Control via enemy CC Resistance reduction, Formation), **Otsutsuki Jigen** (group
   buff under Enabler only), **Human Path Pain** (Ignore Defense at AW1).
10. **Base / Current / Max**: Base shows first stages (Human Path Pain loses Ignore Defense); Current
    evaluates only Ninjas whose Saved Ninja Builds agree and lists the others; on Equipment it says
    to choose Base or Max.
11. Equipment and Accessories tabs: cards show set stages; Why? units read "6-piece set · …" /
    "… pair @R1" / "8-piece bonus".
12. Control chip: tooltip/help says direct CC application is not fully scored yet.
13. **Open in Library** from Why? selects the entry; the header link opens the Library where
    **Advanced filters** still work; **Collections** still lists, edits and filters as before; the
    Library's "Try Guided Discovery" link returns with your choices intact.

## 17. Backlog (not implemented)

* **Compact Strategic Profiles summary in the Library detail** of Ninjas, Equipment and Accessories
  (for example the main profile bands, the hybrid label and a few counters), reusing the current
  engine and the existing `explain`/card projection, never duplicating Guided Discovery (a link to
  its Why? for the full explanation). Recorded at the user's request on 2026-10-06; not started.

## 18. Mechanical Impact CC integration (closed 2026-10-10)

The Ninja Mechanical Impact contract includes CC Application and CC Boost beside Tanking,
Damage and Anti-Control. Production Rust implements the approved adaptive Application B v6
and unified Boost B v8 policies. One original minimum selector (Minor/Moderate/High/Very High)
controls all five profiles; cards and Why reuse the original band labels, badges and colors.
There is no per-profile minimum UI or automatic CC override. Match All/K-of-N and mixed
queries retain independent requirements and coherent witnesses. Layer applies only to Tanking/
Damage; CC scopes remain Self/other compatible ally independently of numeric Impact.
Declarative application, support, counter and opening evidence is reused in cards and Why;
Current Profiles remains legacy. User accepted the final isolated manual review.
See [the production contract](48-mechanical-cc-components.md) and
[closure and validation](reports/2026-10-10-control-hito-b-cierre.md).
Older smoke instructions and incomplete-Control wording above describe historical revisions.
