# ADR-047 — Offline catalogue exchange

Date: 2026-10-10. Scope authorized: full catalogue export, conservative import and an AI authoring
guide in Manage Game Data. Full application distribution and selected-entry patches are later work.

The AI guide follows the interface language, with English as the base documentation. It exports
English instructions and filenames for EN, Spanish for ES. Schema, examples and registry values
keep their original identifiers and game content. The folder picker selects the output destination;
no catalogue entry must be selected. Existing guide folders are preserved using a new numbered folder.

## Full-catalogue distribution

The user subsequently authorized a second ZIP with the current full catalogue, retaining the
original 11-definition trial ZIP unchanged. A resource-relative `bundled-catalogue.json` selects
a checked folder package for a new profile only. The application validates the package and
initializes catalogue and upstream baseline in a temporary SQLite file, then publishes it
atomically. A damaged bundle fails initialization without publishing a partial profile.
Existing profiles ignore the bundle and retain their content and personal data. Without this
manifest, the embedded 11-definition catalogue remains the first-run fallback.

Distribution reads the source catalogue in SQLite read-only mode. Its export shares the exchange
normalization and media verification, and uses the existing folder-package contract with pinned
hashes. It excludes local archive state, personal databases, backups, builds and preferences.
The complete resources stay beside the executable; imported updates can overlay them in AppData.
Repeated asset records sharing identical media bytes install each destination only once.

The application exports its validated effective catalogue, including local content, registered
statuses/help and all registered media. Builds, loadouts, formations, Collections, preferences,
archive choices and databases are excluded. Archived definitions remain part of the exported
content; the recipient keeps its own archive choices.

Exchange uses a single `.uncatalogue` file. Version 1 contains a magic identifier, a bounded
little-endian metadata length, its SHA-256, UTF-8 JSON metadata and streamed media payloads.
Metadata carries canonical definitions, the registry, asset IDs/links and declared media sizes
and hashes. Media paths are `shared/<SHA-256>.<extension>`, preserving asset identity while
preventing a changed image from overwriting old bytes. Export deduplicates equal media and
publishes the complete file atomically. The format has no compression or executable payload.
Limits: 64 MiB metadata, 128 MiB per image, 20,000 media payloads and 4 GiB total payload.
Integrity checks detect damaged files; they do not authenticate the publisher.

Package identity preserves the installed `pack_id`; its version is derived from normalized
content. Re-exporting an imported catalogue produces the same bytes. Import verifies and stages
the entire file before showing a read-only comparison. Prepared media belong to the application,
so changing the original file after preview cannot change what Apply receives.

The existing three-way comparison uses the current catalogue, incoming content and the installed
upstream baseline. Before a baseline exists, the embedded seed is the original reference.
Definitions are indivisible update units. Local edits, deletions and content absent upstream
remain. Registry rows, display groups, combat rules, media and links compare by their identity.
The hypothetical merged catalogue must validate before any catalogue write.

Apply rechecks the preview revision under the shared snapshot/generator lock, preflights and
installs immutable media, takes a mandatory labelled backup and commits the catalogue, baseline
and package receipt in one immediate SQLite transaction. Migration 005 records accepted metadata
hashes. Receiving an already accepted file is a no-op even after a later update; it cannot revert
that later update. A package with no applicable content changes makes no write or backup.
An older, previously unseen package can still propose updates; users review the comparison.
Restoring a catalogue backup also restores its baseline and receipt history.

Media, staging and backup roots derive from the physical opened catalogue path, covering Windows
AppData redirection. File selection remains in native Rust dialogs. The frontend receives a
prepared token and revision, never supplies an arbitrary source/destination path. Debug-only
picker-answer hooks support real WebView2 tests and are absent from release builds.

The AI guide is bundled as text/schema/examples and exported with the current registry/vocabulary.
Each export creates a complete new folder, preserving an existing guide. Individual JSON import
remains the existing Draft → Validate → Preview → Apply flow; images are selected in the manager.
Statuses remain form-authored. Exported packages include the registered states those entries use.
