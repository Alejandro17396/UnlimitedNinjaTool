# M10 — Contextual Status Help

Status: **ACCEPTED AND CLOSED — 2026-10-04**.
Authorized: 2026-10-04. Baseline: `b3b8ed1`; latest closed milestone: M9.2.
Closure commit: `feat(status-help): close M10 contextual status help` (resolve its hash with Git).

## Closure decision and final correction

The user manually reviewed the feature, accepted its behavior and explicitly requested closure after fixing the passive CC Resistance hover in Izanami/Guren. No further manual approval is required for this correction. The milestone closes with the deliberately deferred interpretation issues below.

`passive-stat-exclusions.json` records the original/display bonus texts and ALWAYS/MODIFY_STAT control-resistance actions of Izanami/Guren Equipment and Accessories. These passive contributions remain visible and calculated, but no longer receive a battle-state underline, icon or removal explanation. The same evidence suppresses their Structured Effects annotations using the existing effect-row identity. Bond, Strong, CC-free and other genuinely applied states retain their help. Neither gameplay contracts nor source/display text change. The 35 exact text forms have no collisions with the other definitions in the current package; 19 static action references are covered. Changed catalogue wording/identities require updating this presentation evidence.

## Agreed behavior

Recognized status names have a discreet dotted underline. Hover, keyboard focus or click shows English meaning, real icon when available, removal rules and source-specific qualifications. Ordinary descriptions/Structured Effects use a tooltip. Existing item/set/Builder/Generator popovers use a stable explanation area within the same card; the parent stays open and its description remains visible. Help remains while reading the card and changes when another status is selected.

Scope: three Libraries, Ninja/Equipment/Accessory Builders, both Generators, shared previews, active bonuses and conditional Structured Effects. Source/display text remains literal. No profile installation or gameplay/evaluator change. English only; future translations are outside M10.

## Inventory and direct user decisions

Read-only inventory: 185 definitions (81 Ninjas, 55 Equipment, 49 Accessories), 739 prose/bonus records, 58 referenced named states. Ability titles alone do not establish status application; inline awakening effects are included. Status Intake has 98 active entries/109 icons, including stat modifiers and two evidence records for one Heal Forbid identity. Four unknown/discontinued entries remain out of scope. Bundled glossary provenance and the occurrence inventory preserve the evidence.

- **Void is an uncleansable protective Buff:** avoids incoming skill damage, not normal attack damage. Latest direct user clarification overrides the older Ninja Intake interpretation (suppression of the affected ninja's outgoing Special damage) for this help. That conflict is recorded; Intake and combat rules are unchanged.
- **Soul Imprisonment is an uncleansable Buff with a drawback:** Control Rate +15 pp, CC Resistance +15 pp, ordinary Fury gains/restoration blocked. Independent of Imprison/Forbid Fury.
- Petrochemical, Void and Soul Imprisonment have no acquired icon: show meaning without an image; no substitutes.
- Explicit source magnitude wins. Strong default 20% applies to both Avoid Injury Rate/Final Damage Reduction; explicit 10%/15% replaces both. Shatter Storm default 15% includes Susanoo 10%; Wind Release default 10% includes Guren 8%. If occurrence magnitude cannot be safely extracted, explain the applying-source rule and default.
- Heal Forbid normally prevents healing. Sasuke (Taka)'s explicit 70% Heal Reduction State reduces received healing by 70%, not 100% or a proc chance.
- Guren/Mekansm Equipment Immune Weaken State is skill-only resistance. Super Dodge/S-Super Dodge attacker bypass differs from receiving the buff. Percentage/ranked avoid control is CC Resistance; Uchiha Mikoto's absolute status is CC-free.
- Latest user confirmation accepted the inventory's confirmed aliases. Use original/manifest evidence for contextual mappings; no fuzzy matching.

## Architecture and validation

See [ADR-035](adr/ADR-035-contextual-status-help.md). Help data/icons are bundled presentation resources independent of combat rules. Local lookup makes no request on hover. Shared rendering preserves text and table sorting strings. Existing popovers provide their own embedded help scope instead of activating a second parent-controlled card.

## Implementation

- `frontend/src/status-help/catalogue.json`: 103 English help entries, descriptions, categories, removal rules, defaults and provenance. Modifier captions and the historical CC Resistance alias are recognized; the latter has the scoped passive correction above. A broader distinction between passive/temporary modifiers is deferred. 109 acquired icons (108 PNG, one JPEG) are bundled byte-identically, retaining historical variants; the preferred documented icon is shown. The loader includes the acquired JPEG for Acceleration.
- `source-bindings.json`: 45 exact prose bindings for scoped aliases; general aliases are matched as whole phrases longest-first. Unknown typed states explicitly say their effect is not documented. Unresolved free-text names stay unlinked.
- `data/status-help/inventory.json`: 185 source hashes, all 813 expected state/text pairs and accepted decisions. Coverage test verifies recognition and unchanged source bytes.
- Shared `StatusText` and `EmbeddedStatusHelp`: one ordinary tooltip at a time, keyboard/click support, stable embedded explanation while reading the parent card, independent scroll areas and viewport-aware card placement. Source/display text keeps every original character.
- Rust presentation references carry Apply Status identity, magnitude (including zero) and optional removal override to Structured Effects. Combat/evaluation behavior remains unchanged.

## Accepted manual review

Use the normal release executable `target/release/unlimited-ninja-desktop.exe` after restarting any older app instance. Hover the dotted-underlined state names. Review an ordinary bonus/Structured Effect and a status inside an item/set/Builder/Generator preview; the latter should update the explanation below its description without opening another floating card. Test Original source, keyboard focus, click and Escape, switching pinned previews, and the three iconless states when present in your installed catalogue.

Confirm Sasuke (Taka) 70% Heal Reduction, explicit Strong/Shatter Storm/Wind Release strengths, the skill-only Weakened protection, attacker bypass, and the latest Void/Soul Imprisonment interpretation. Unknown source strengths keep the applying-source/default explanation. Future rewritten ambiguous prose needs a new evidence binding; matching is deliberately conservative.

The review instructions above describe the delivered UI. The user has now accepted and authorized closure, including the scoped correction and deferrals.

## Correction after closure (2026-10-04): CC Resistance stat versus state

Normalizing `display_text` made many passive lines read `CC Resistance +N%`, which the recognizer took for the CC Resistance state. Fixed in a separate correction commit:

- **General rule, not a list.** `recognition.ts` skips an alias listed in `passive-stat-exclusions.json` `statLabelAliases` (today only `CC Resistance`) when the mention is, by itself, a segment of the text (nothing before it up to the previous line, comma or sentence break; after it only its value, `+30%` or `by 30%`, or nothing, as in the label cell of a Structured Effects row). A state wording keeps more words around it (`increase all allies CC Resistance +25% for 2 rounds`, `enter CC Resistance state (20%)`) and is recognized. A typed Apply Status reference is always the state. The Izanami/Guren records stay as explicit evidence. A test fails if a new help alias collides with a stat name that is not listed.
- **Two states, two icons.** The icon with the minus mark is now `guide:reduce-the-chance-of-being-controlled`, renamed `CC Resistance reduction` (Debuff; aliases `Reduce the chance of being controlled`, `CC Resistance reduction`, `Decrease CC Resistance`). The increase is the new `guide:cc-resistance-increase` (`CC Resistance`, Buff), which shares the CC-free State icon (no minus mark). Per the user's in-game observation; the Intake manifest had labelled the minus icon as the historical CC Resistance buff, so this supersedes that reading.
- **Guard resolved.** The Agility pair now reads `increase all allies CC Resistance +25% for 2 rounds` ([docs/29](29-intake-import-status.md)); the passive `CC Resistance +30%` is plain, the +25% is the state with the increase icon, and the wrong CC-free bindings of Guard are removed. The inventory records the new Guard hash and pair.
- **Reanimated.** Its CC-free bindings are removed too (it is not absolute immunity), so `Immune Control Rate` is plain text with no icon. Its text is unchanged: the user suspects the effect may actually raise allies' CC and will confirm it in the game before it is rewritten or linked to the reduction icon.

## Deferred review for the next agent (as left at M10 closure)

At the user's explicit request, **do not fix Guard or Reanimated as part of M10 closure**. Their existing presentation bindings remain unchanged:

- Guard Accessories AGILITY: `Success Rate of Immune Control +25%` after being attacked is a temporary increase of CC Resistance for 2 rounds. Its Intake manifest already documents `MODIFY_STAT stat:control_resistance +25`. The M10 `source-bindings.json` incorrectly associates the text with CC-free; the combat contract remains prose/evidence, outside Static Summary. The static +30 is separate.
- Reanimated Accessories FORCE: `decrease enemies Immune Control Rate by 25%` after skill is a resistance reduction, not absolute CC-free. The presentation binding remains deferred.
- The Bubbles Technique ninja binding contains a related `immune control rate` phrase needing contextual review. Broader stat-modifier/passive recognition must not infer a battle state just from a stat name. The historical CC Resistance glossary entry currently says `Reduces CC Resistance` because its source mechanic lacks a direction; this wording also requires the next contextual review rather than an invented generic direction.
- Display terminology normalization is a separate Intake/package matter; [docs/29](29-intake-import-status.md) records the generated normalized package and its installation status. Do not infer that a visible old phrase means Static Summary calculations are wrong, or install a package into a real profile without the relevant authorization.

These are known deferred presentation issues, not corrected combat mappings. Other-agent work should start from the M10 closure commit and preserve its shared help behavior and this scoped passive fix. No new milestone or general audit is started here.

## Validation evidence

- Full Rust workspace test suite passed; six presentation tests include the new source identity/zero/70%/removal reference checks. Workspace Clippy with warnings denied and Rust formatting passed.
- Final full frontend regression suite: **341/341 passed** (16 files, two workers), including the acquired JPEG icon check; 28 targeted help/recognition tests also passed for the scoped passive correction, preserved applied states and unchanged Guard/Reanimated interpretation. Inventory coverage validates all 813 named-state pairs and hashes of the 185 unchanged package definitions; all 109 bundled icon hashes match their Intake manifests. An earlier unrestricted-worker run hit an existing Generator test's five-second timeout under concurrent Rust compilation; two-worker full runs passed without changing that test.
- All 16 isolated real Windows/WebView2 desktop checks passed, including M10 plus existing Libraries, all Builders, saved data, filters and both Generators. Opening focus-scroll settling and measured placement fix the enlarged-card switch regression. Screenshot review confirmed ordinary tooltips, real icons, embedded help, independent description scrolling and source controls.
- TypeScript, Prettier and Vite build passed. Final debug/release executables rebuilt successfully with the scoped passive fix; the extended M10 desktop check verifies Izanami/Guren bonuses, item cards and Structured Effects alongside applied-state help. Vite emits a bundle-size advisory for the approximately 700 kB main bundle including bundled help/icons; status lookup is local and makes no hover request.
- Intake and catalogue-package content were read-only. No real-profile launch, installation, or schema/data-pack/engine change was performed. All implementation/evidence/icons and this accepted correction belong to the closure commit.
