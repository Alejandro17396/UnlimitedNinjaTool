# ADR-042 — A Draft is the complete JSON document, evaluated against an in-memory overlay; nothing applies it yet

Date: 2026-10-06. Status: accepted and closed 2026-10-06 (see
[docs/40](../40-game-data-manager-drafts.md)).

## Context

The Game Data Manager must let the user prepare catalogue changes (manual entry, AI-produced JSON,
copies of existing content) and see exactly what would be stored, before any write exists. The
domain types lose nothing (`extra` is flattened) but re-serializing them adds schema-refused nulls and
reorders fields (docs/39 §9), the catalogue stores each definition's text verbatim (ADR-015), and many
real definitions carry fields no form will ever model (evidence JSON, notes, identities from intake).
Validation already exists as typed issues (`content_issues`, the Audit) over a stored catalogue.

## Decisions

1. **The Draft's source of truth is the complete JSON text of the definition** (`Draft.document`),
   with `kind`, `mode` (CREATE/EDIT/DUPLICATE), `target_id`, `base_revision` and `origin`. A form is a
   partial editor that writes the paths it shows into that document; the document is never rebuilt
   from domain types or form fields. An untouched Edit is the stored text byte for byte.
2. **Canonical equality defines "no change"**: two documents are the same definition exactly when
   `canonical_document(parse_content(text))` are equal (the rule package updates and provenance use).
   Formatting, order, schema-optional nulls and serde's empty defaults are never changes. Drafts never
   serialize domain types to produce a document, so they never write the three nulls of docs/39 §9.
3. **Validation in context = the Audit over an overlay.** The stored catalogue (read unvalidated)
   with the Draft substituted (Edit) or appended (Create/Duplicate) is audited in memory and the
   findings are filtered to the Draft's definition and pieces; Draft-specific rules (immutability,
   custom IDs, collisions, internal IDs) are added. Errors block "Ready"; warnings never do.
4. **Preview = the Library's own detail over an `InMemoryCatalogue` of that overlay**, plus a
   field-by-field diff of the canonical forms, the media links (pending when missing) and the impact
   on saved data and other definitions. Nothing is written to preview.
5. **Every Draft carries `base_revision`**; a different stored revision makes it STALE (never ready);
   the user re-bases (document kept) or reloads explicitly. This is the optimistic lock of the
   future Apply.
6. **Identities**: custom content is `<kind prefix>custom:<slug>` (pieces, skills, effects likewise),
   which the existing conventions and listings accept and no package uses. In an Edit the content ID,
   piece IDs and slots, and existing stages are immutable (errors if changed in JSON; read-only in the
   form). Duplicate remaps every identity, distinct old ID to distinct new ID.
7. **Import is always Import → Draft.** The simple canonical document is accepted verbatim; the
   versioned envelope `{format: "unlimited-ninja/entry", version: "1", kind, entry, assets,
   registry_additions}` is recognised, its entry kept as exact text, and its assets/registry
   additions reported as not available (never applied). The stats/status registry is not editable.
8. **Visual effect editing only for static simple effects** (`ALWAYS`/`IMMEDIATE`/while active, no
   conditions or chance, side/include-self/roles targets, `MODIFY_STAT`/`ADD_IMMUNITY` with known
   fields). Everything else is read-only in the form, kept intact, editable in JSON. No prose parser.
9. **Drafts live in memory only** (frontend session held by `App`); every Draft command is read-only
   and none reaches `GeneratorState::write_catalogue`.

## Consequences

- The next milestone's Apply writes `Draft.document` as the stored text after re-checking
  `base_revision` and re-running the same evaluation inside the write path.
- Any field the catalogue gains later survives Drafts without code changes; the form can grow path by
  path.
- Evaluating re-validates the whole overlay (~1.3 s in a debug build for 185 definitions); acceptable
  on demand, to be revisited if it is ever run on every keystroke.
