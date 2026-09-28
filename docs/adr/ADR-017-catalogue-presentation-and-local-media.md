# ADR-017 — Player catalogue, original prose and local media

Status: accepted for Milestone 4. No game calculations change.

## Source audit before implementation

At the initial audit, the five fixtures contained no original Talent/Skill descriptions. Three `source_text` strings are short interpretation notes (Natsu AW2 replacement, Natsu skill patch, Shodai AW3 cancellation), not complete original prose. The supplied Natsu Stats Card contains attributes, metadata and ability names, not descriptions. Original descriptions must be supplied independently; missing originals are explicitly shown as unavailable, never generated from effects.

The user subsequently supplied separate original descriptions for all three ninjas, including their recorded awakenings. These are preserved verbatim in the corresponding sections with language and provenance; missing future originals still use the unavailable state.

Add an optional `original_text` object (`text`, `language`, `provenance`) independently to Talent, Skill and each Talent/Skill Awakening. Preserve the existing interpretation notes separately. Add optional typed ninja catalogue attributes (value/growth for Force, Chakra, Agility, Power), rating and `catalog_source`. These are catalogue metadata, not mechanical contribution sources or inferred final stats. Existing v0.3 documents remain readable; additive fields are schema-validated. The user's Power value is retained as specified even though the supplied screenshot labels that display slot HP; no Power-to-HP formula is inferred.

## Presentation

Application-owned DTOs separate player overview, individual structured action rows, and the complete existing technical inspector. Rust supplies stat names, operations, targets and units. Structured rows are not an evaluated loadout and include explicit stage/source context; awakening alternatives are never summed. React only sorts, filters, paginates and formats presentation. The reusable table renders the current page only. Original prose is rendered verbatim as text, without HTML interpretation.

UI resources live in an English resource module with a locale boundary for future translations. Source-content language remains separate from UI language. Technical data is opt-in and collapsed by default.

## Media and persistence

Rename the two legacy directories to accessories/equipment; preserve every file, including unused and duplicate legacy files. Register exactly the three Natsu assets and eight Senju pieces by explicit asset/entity/role references. Filenames do not determine runtime relationships. Manifest paths are relative to the existing assets root and use portable names.

Bundle the selected local files as external Tauri resources. A narrow local asset protocol resolves only registered AssetIds from SQLite, checks canonical containment inside the resource assets directory and serves supported media types. Missing/unsupported media yields a placeholder. GIF previews mount only in an explicit modal and unmount on close. No thumbnails, cache, conversions, online access or media management.

The reference pack is enriched using the existing transactional import path; no new SQLite migration and no automatic datapack updater. Existing databases are not silently replaced at startup. Updating the local development catalogue uses an explicit CLI import with a backup retained first.

Milestone 4.1 exception: ADR-018 adds a backed-up startup repair only for the exact known legacy reference pack, performed inside the actual desktop process after discovering Windows AppData package redirection. Custom catalogues remain preserved.
