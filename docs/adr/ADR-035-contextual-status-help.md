# ADR-035 — Bundled contextual status help

Date: 2026-10-04. Status: accepted; M10 accepted and closed.

## Context

Names vary across original/display prose, some known states lack engine identities/icons, and parameters belong to the applying source. The existing controller allows one active popover; reusing it for a nested help card would replace the parent or be blocked by pinning.

## Decision

Bundle an English, provenance-bearing presentation glossary and byte-identical acquired icons with the frontend, independently of data packs, gameplay registries and user databases. Missing engine IDs do not prevent help; missing icons omit the image. Unknown meanings say they are not documented. Annotate text spans without regenerating prose.

Recognize confirmed whole phrases longest-first, using source/context evidence for historical or ambiguous aliases. No fuzzy matching or global interpretation of Shield, percentage/ranked avoid control, buff-dispel actions or ability titles as statuses. Reliable explicit occurrence/typed magnitude wins; otherwise explain the source/default rule. The latest Void clarification is an explicit presentation decision with the prior-source conflict preserved.

Reuse shared status text in bonuses, ninja prose and effect cells. Optional typed presentation references retain status identity/parameters in Structured Effects; sorting remains over the original string.

Ordinary text opens an accessible viewport-bounded tooltip. Existing hover cards provide a separate embedded help context and reserved footer outside the scrollable description. Selecting help does not change parent active/pinned state. Omit the footer when no state is recognized. Shared rendering covers Libraries, all Builders and both Generators.

## Consequences

The accepted closure corrects passive CC Resistance in Izanami/Guren with versioned text/action evidence, including Structured Effects. A stat label alone is not proof of an applied battle state. The user explicitly defers broader modifier context and Guard/Reanimated associations; see the M10 report before changing them.

No live Intake reads, catalogue/profile installation, engine changes or per-hover IPC. Bundled evidence is versioned with the application. New text can reuse confirmed general names; unresolved mappings remain unlinked. Source-specific mappings are checked against the inventory. No language selector is introduced.
